//! The parser's staged handle and the safe forms built on it.
//!
//! A grammar function takes `this: Ps<'_, 's, 'a, E>`: the parser, borrowed
//! exclusively, allocating at the brand `'s` (see `compat::stage`). What it
//! allocates and returns is typed `'s` (`Node<'s, T>`, `RefNode<'s, T>`,
//! `ArenaSlice<'s, T>`), a null result is `None`, and a tentative reading is
//! a closure given to [`Staged::tentative`], whose nodes can leave it only
//! by being kept. The functions are associated functions of [`Staged`];
//! those of other files are reached through a per-file `…Deps` trait of
//! static functions, which stands in for the callback parameters of the raw
//! form.
//!
//! The stage owns every field that can outlive a speculative reading.
//! Only ordinary state and parser effects are handled here.
use super::ast_declarations_h::FunctionBody;
use super::ast_expressions_h::{
    BitIntLiteralExpr, ChooseExpr, FloatingLiteralExpr, GenericExpr, ImaginaryLiteralExpr,
    LambdaExpr, LiteralExpr, SelectionKind, StringLiteralExpr, WideBitIntLiteralExpr,
};
use super::ast_h::{
    ArenaSlice, Attribute, CompoundStmt, ExprKind, TemplateArgument, TemplateParameterList,
};
use super::ast_names_h::Name;
use super::fundamental_type_h::FundamentalType;
use super::identifier_table_h::Identifier;
use super::name_conflicts_h::{ConflictScope, StatementConflict};
use super::name_scopes_h::{NameBinding, NameCategory, ScopeRef};
use super::parse_token_stream_h::kUnsignedBitIntLiteral;
use super::parse_token_stream_h::{StoredToken, TokenRun};
#[cfg(test)]
use super::parser_h::{Linked, SpecifierInfo};
use super::parser_h::{Parser, ParserOwner};
use super::parser_state_h::ParserState;
use super::parser_state_h::{
    Checkpoint, DeferredBody, DeferredLambda, ParserFailure, ParserThrown, TokenPayload,
};
use crate::compat::arena_h::ReservedWithChild;
use crate::compat::arena_slice::CountedBytes;
use crate::compat::node::{
    Child, DerivedNode, DraftNode, LateFill, LateRecord, Must as _, Node, NodeHead, RefNode,
};
use crate::compat::scratch_list_h::RecordFrame;
#[cfg(test)]
use crate::compat::stage::StageHost;
use crate::compat::stage::{
    Carry, CellRestore, DeferredHead, LateQueue, LiftRefNode, Liftable, LinkedTables, ManagedStage,
    Outlives, PendingCell, PendingWriter, Run, RunQueue, Saved, ScopedCell, SnapshotCell, Spec,
    Speculated, StageState, TailLink, Window,
};
use crate::compat::zeroed::Zeroed;
use crate::compat::{BadAlloc, byte_string::StringError, process};
use std::marker::PhantomData;
use std::ptr;

/// Publish the tree of this translation unit. The host borrow is shorter
/// than the unit's exclusive loan of the arena. Only the branded tree
/// is lifted to that loan.
pub(super) fn parse_root<'a>(
    parser: &mut ParserOwner<'a, super::macro_expander_h::ExpansionFailure>,
) -> Result<
    Option<RefNode<'a, super::ast_h::TranslationUnit>>,
    super::syntax_unit_h::SyntaxUnitFailure,
> {
    parser
        .0
        .run::<Option<LiftRefNode<super::ast_h::TranslationUnit>>, _>(|root, _| {
            Ok(super::parser_bindings::staged::Staged::parse_translation_unit(root)?)
        })
}

pub type Ps<'p, 's, 'a, E> = Spec<'p, 's, ManagedStage<'a, Parser<'a, E>>>;

impl<'a, E: ParserThrown> StageState for Parser<'a, E> {
    type Fields = (
        ScopedCell<Attribute>,
        ScopedCell<TemplateParameterList>,
        PendingCell<Attribute>,
        SnapshotCell<Name>,
        LateQueue<LambdaExpr, DeferredLambda<'a>>,
        LinkedTables<
            'a,
            ScopeRef<'a>,
            TemplateArgument,
            super::ast_declarations_h::EnumSpecifier,
            CompoundStmt,
        >,
        RunQueue<FunctionBody, DeferredBody<'a>, StoredToken<'a>>,
    );
    type Checkpoint = Checkpoint<'a>;
    type Error = BadAlloc;

    #[inline(always)]
    fn save(&self, fields: &Self::Fields) -> Checkpoint<'a> {
        self.state.save(fields.4.len())
    }
    #[inline(always)]
    fn before_restore(&self, checkpoint: &Checkpoint<'a>) {
        self.state.before_restore(checkpoint)
    }
    #[inline(always)]
    fn restore(&self, checkpoint: &Checkpoint<'a>) -> Result<(), BadAlloc> {
        self.state.restore(checkpoint)
    }
    fn restore_failed(error: BadAlloc) -> ! {
        process::terminate(StringError::Allocation(error))
    }
    #[inline(always)]
    fn rooted(&mut self) {
        self.state.conflicts().clear_statement_name();
    }
}

/// What every converted file needs from the rest of the grammar to keep a
/// region: the bodies of the lambdas the region deferred.
pub(super) trait CommitDeps<'a, E: ParserThrown> {
    /// Parser::parse_deferred_lambdas, for the lambdas from `from` on.
    fn parse_deferred_lambdas<'s>(
        this: Ps<'_, 's, 'a, E>,
        from: QueueMark<'s, LambdaQueue>,
    ) -> Result<(), ParserFailure<E>>;
    /// Parser::parse_deferred_reading_lambdas: the same, for the commit of
    /// a statement's reading ([`Staged::reading`], item B.5).
    fn parse_deferred_reading_lambdas<'s>(
        this: Ps<'_, 's, 'a, E>,
        from: QueueMark<'s, ReadingLambdas>,
    ) -> Result<(), ParserFailure<E>>;
}

/// The shared-bodies list of a statement's readings (C++ read_statement's
/// `shared`, item B.5), made by [`Staged::with_shared_bodies`] at brand `'s`
/// and given to its body by reference. A reading of the statement is a
/// region opened with it ([`Staged::reading`]); the reading's commit shares
/// lambda bodies without undo entries, which is right one region below the
/// list only (ParserState::push_shared_body). Every handle of brand `'s` is
/// at the list's depth (a region's handle has a brand of its own, and the
/// brand is invariant), so a reading opened with this token is one region
/// below the list. There is no constructor outside this module.
pub(super) struct SharedReadings<'s> {
    _brand: PhantomData<fn(&'s ()) -> &'s ()>,
}

/// The lambda queue (C++ `lambdas_`), as a [`QueueMark`] parameter.
pub(super) enum LambdaQueue {}

/// The lambda queue as the commit of a statement's reading sees it (C++
/// the same `lambdas_`; item B.5): a [`QueueMark`] parameter made only by
/// that commit ([`Staged::reading`]), at the brand of the readings'
/// shared-bodies list. A body such a commit shares needs no undo entry.
pub(super) enum ReadingLambdas {}

/// The two lambda marks (sealed): which commit a run of deferred lambdas
/// is parsed for, and so whether a body it shares with the readings of a
/// statement gets an undo entry ([`LambdaWindow::share`]).
pub(super) trait LambdaMarks: lambda_marks::Sealed {
    /// ParserState::push_shared_body's `logged`.
    const LOGGED: bool;
}

mod lambda_marks {
    pub trait Sealed {}
    impl Sealed for super::LambdaQueue {}
    impl Sealed for super::ReadingLambdas {}
}

impl LambdaMarks for LambdaQueue {
    const LOGGED: bool = true;
}

impl LambdaMarks for ReadingLambdas {
    const LOGGED: bool = false;
}

/// C++ `DeferredLambda`, staged (the entry `parse_deferred_lambdas(first)`
/// reads, item E): a lambda whose body was skipped, the token range of the
/// body, and what its parse restores. `lambda` fills the body cell (C++
/// `deferred.lambda->body = body`). Made only by [`Staged::lambda_take`].
pub(super) struct QueuedLambda<'s, 'a> {
    pub(super) lambda: LateRecord<'s, LambdaExpr>,
    pub(super) begin: u32,
    pub(super) end: u32,
    pub(super) scope: ScopeRef<'a>,
    pub(super) log: u32,
    pub(super) definite_type: u8,
    pub(super) special_member_clause: bool,
}

/// C++ `parse_deferred_lambdas`' local `shared` and `next_shared` (item E):
/// the shared-bodies list of the enclosing statement's readings, if any,
/// while the state's cell is null. Made by [`Staged::with_lambda_window`]
/// for one call; `'w` is that call's own (a window cannot be exchanged with
/// a window of another call), `'s` the brand of the commit.
pub(super) struct LambdaWindow<'w, 'v, 's> {
    shared: &'w mut Window<'v, 's, CompoundStmt>,
    next: usize,
}

impl<'s> LambdaWindow<'_, '_, 's> {
    /// C++ the search of `shared` for a body that another reading of the
    /// statement parsed for the lambda at `begin`: on a match, the body
    /// (which a restore may have dropped: None), and later searches resume
    /// after it (`next_shared = match + 1`); without one, or without a
    /// list, `None`.
    pub(super) fn shared_body(&mut self, begin: u32) -> Option<Option<Node<'s, CompoundStmt>>> {
        let mut matched = self.next;
        while let Some((key, body)) = self.shared.at(matched) {
            if key >= begin {
                if key == begin {
                    self.next = matched + 1;
                    return Some(body);
                }
                break;
            }
            matched += 1;
        }
        None
    }

    /// C++ `if (shared != nullptr) shared->push_back(std::make_pair(begin,
    /// body))`: the body parsed for the lambda at `begin`, for the other
    /// readings of the statement.
    pub(super) fn share<'a, E: ParserThrown>(
        &mut self,
        _this: &Ps<'_, 's, 'a, E>,
        begin: u32,
        body: Node<'s, CompoundStmt>,
    ) -> Result<(), BadAlloc> {
        self.shared.append(begin, body)
    }
}

/// A length of one of the state's queues (C++ `auto first = lambdas_.size()`,
/// the commit hook's `base`), at brand `'s` (C 6.4).
///
/// While a handle of brand `'s` is alive, every entry at or past the mark was
/// queued through that handle or by a region kept into it: entries of a
/// rewound region are truncated by its restore, and nothing else pushes. An
/// entry that is filled later (a lambda's body, a deferred function body) is
/// therefore filled at `'s` exactly, never across brands. A lambda mark is
/// made by [`Staged`]'s commit of a kept region, from that region's
/// checkpoint, at the brand it is kept into (review K2-5: what the commit
/// dereferences was queued by the region being kept, by construction), and by
/// [`Staged::lambda_mark`] at the queue's current length (item D). The
/// brand is invariant, there is no public constructor, and it is neither
/// `Copy` nor `Clone`, so it is used by the call it is given to only.
pub(super) struct QueueMark<'s, Q> {
    len: usize,
    _brand: ScopeBrand<'s, Q>,
}

impl<Q> QueueMark<'_, Q> {
    /// The queue's length at the mark.
    #[inline(always)]
    pub(super) fn len(&self) -> usize {
        self.len
    }
}

/// The deferred-body queue (C++ `deferred_`), as a [`QueueMark`] parameter.
pub(super) enum BodyQueue {}

/// The tokens of a skipped function body (C++ the `TokenRun` that
/// `tokens_.capture(begin, tokens_.position(), runs_)` returns), at brand
/// `'s`: captured into the run arena by a handle of brand `'s` (a restore of
/// that brand's region, or of an enclosing one, rewinds it) or a part of the
/// run being replayed, which lives longer. The run is private: safe code
/// cannot read its tokens, keep a copy past the brand, or push it into the
/// stream except through [`Staged::with_replayed_run`].
///
/// A class body's run scope ([`Staged::run_scope`]) also rewinds the arena,
/// inside the brand. So the handle records the arena's rewind count when it
/// is made, and [`Staged::defer_body`] and [`Staged::with_replayed_run`]
/// stop the program if the arena was rewound since (request S-9; the C++
/// never queues or replays a run across a rewind).
pub(super) type BodyRun<'s, 'a> = Run<'s, StoredToken<'a>>;

pub(super) struct QueuedBody<'s, 'a> {
    pub(super) target: LateRecord<'s, FunctionBody>,
    run: BodyRun<'s, 'a>,
    pub(super) scope: ScopeRef<'a>,
    pub(super) allow_ctor_initializer: bool,
}

impl<'s, 'a> QueuedBody<'s, 'a> {
    #[inline(always)]
    pub(super) fn new(
        target: LateRecord<'s, FunctionBody>,
        run: BodyRun<'s, 'a>,
        scope: ScopeRef<'a>,
        allow_ctor_initializer: bool,
    ) -> Self {
        Self {
            target,
            run,
            scope,
            allow_ctor_initializer,
        }
    }

    #[inline(always)]
    pub(super) fn run(&self) -> &BodyRun<'s, 'a> {
        &self.run
    }
}

/// What C++ `parse_lambda_expression` reads into a `DeferredLambda` before
/// it skips the body: the stream position, the scope log's mark and the two
/// cells the body parse restores (made by [`Staged::lambda_start`]; private,
/// so a queued entry holds only values the kernel read).
pub(super) struct LambdaStart {
    begin: u32,
    log: u32,
    definite_type: u8,
    special_member_clause: bool,
}

/// The staged grammar: the functions of the parser's files in the safe form,
/// with the rest of the grammar they call given by `G` (each file bounds it
/// by its own `…Deps` trait). A type only; it is never constructed.
pub(super) struct Staged<'a, E, G>(StageBrand<'a, E, G>);

impl<'a, E: ParserThrown, G: CommitDeps<'a, E>> Staged<'a, E, G> {
    /// A tentative reading (C++ `Tentative`): `body` parses with a handle of
    /// its own brand. `Kept(v)` commits the region where the C++ called
    /// `commit()` and returns `v` at the caller's brand; `Rewound(r)` and an
    /// error restore the parser as the guard's destructor did (`Rewound` is
    /// also the C++ `abandon()`: the caller goes on with another reading).
    /// Code that followed `commit()` inside the guard's scope moves after
    /// the call.
    #[inline(always)]
    pub(super) fn tentative<'s, L, R>(
        this: Ps<'_, 's, 'a, E>,
        body: impl for<'i> FnOnce(
            Ps<'_, 'i, 'a, E>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, ParserFailure<E>>,
    ) -> Result<Speculated<L::At<'s>, R>, ParserFailure<E>>
    where
        L: Liftable + 's,
    {
        this.speculate::<L, R, ParserFailure<E>>(body, Self::commit)
    }

    /// [`Staged::tentative`] for a region that reads values of the caller's
    /// brand (C++: locals parsed before the guard, such as a name):
    /// `carried` reaches `body` at the region's brand (`Spec::speculate_with`;
    /// a closure cannot narrow it itself, review S-S3).
    #[inline(always)]
    pub(super) fn tentative_with<'s, C, L, R>(
        this: Ps<'_, 's, 'a, E>,
        carried: C::At<'s>,
        body: impl for<'i> FnOnce(
            Ps<'_, 'i, 'a, E>,
            C::At<'i>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, ParserFailure<E>>,
    ) -> Result<Speculated<L::At<'s>, R>, ParserFailure<E>>
    where
        C: Carry + 's,
        L: Liftable + 's,
    {
        this.speculate_with::<C, L, R, ParserFailure<E>>(carried, body, Self::commit)
    }

    /// [`Staged::tentative_with`] for a region that opens a scratch frame
    /// and leaves it to the caller: the C++ `ListFrame` opened inside a
    /// `Tentative` and taken after `commit()` (`parse_for`'s specifiers,
    /// taken after the `RangeForStmt` is made). `frame` is the caller's
    /// frame, opened where the C++ guard is; `body` pushes into the region's
    /// frame it is given, whose records become `frame`'s when the region is
    /// kept and are dropped otherwise (`RecordFrame::speculate_with`).
    #[inline(always)]
    pub(super) fn tentative_with_frame<'s, V, C, L, R>(
        this: Ps<'_, 's, 'a, E>,
        frame: &mut RecordFrame<'_, 's, V>,
        carried: C::At<'s>,
        body: impl for<'i, 'g> FnOnce(
            Ps<'_, 'i, 'a, E>,
            &mut RecordFrame<'g, 'i, V>,
            C::At<'i>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, ParserFailure<E>>,
    ) -> Result<Speculated<L::At<'s>, R>, ParserFailure<E>>
    where
        C: Carry + 's,
        L: Liftable + 's,
    {
        frame.speculate_with::<_, C, L, R, ParserFailure<E>>(this, carried, body, Self::commit)
    }

    /// A reading of a statement (C++ the `Tentative attempt` of
    /// read_statement's loop, item B.5): [`Staged::tentative`] opened one
    /// region below the readings' shared-bodies list, whose commit is the
    /// reading's (`CommitDeps::parse_deferred_reading_lambdas`).
    #[inline(always)]
    pub(super) fn reading<'s, L, R>(
        this: Ps<'_, 's, 'a, E>,
        _readings: &SharedReadings<'s>,
        body: impl for<'i> FnOnce(
            Ps<'_, 'i, 'a, E>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, ParserFailure<E>>,
    ) -> Result<Speculated<L::At<'s>, R>, ParserFailure<E>>
    where
        L: Liftable + 's,
    {
        this.speculate::<L, R, ParserFailure<E>>(body, Self::reading_commit)
    }

    /// [`Staged::reading`] for a reading that reads values of the caller's
    /// brand (read_statement's statement attributes): `carried` reaches
    /// `body` at the reading's brand, as [`Staged::tentative_with`] carries.
    #[inline(always)]
    pub(super) fn reading_with<'s, C, L, R>(
        this: Ps<'_, 's, 'a, E>,
        _readings: &SharedReadings<'s>,
        carried: C::At<'s>,
        body: impl for<'i> FnOnce(
            Ps<'_, 'i, 'a, E>,
            C::At<'i>,
            Outlives<'s, 'i>,
        ) -> Result<Speculated<L::At<'i>, R>, ParserFailure<E>>,
    ) -> Result<Speculated<L::At<'s>, R>, ParserFailure<E>>
    where
        C: Carry + 's,
        L: Liftable + 's,
    {
        this.speculate_with::<C, L, R, ParserFailure<E>>(carried, body, Self::reading_commit)
    }

    /// The commit of a reading: as [`Staged::commit`], with the reading's
    /// lambda hook.
    #[inline(always)]
    fn reading_commit<'s>(
        this: Ps<'_, 's, 'a, E>,
        checkpoint: &Saved<Parser<'a, E>>,
    ) -> Result<(), ParserFailure<E>> {
        Self::commit_lambdas(this, checkpoint, G::parse_deferred_reading_lambdas)
    }

    /// The commit of a kept region (the C++ `commit()`): the kept callback
    /// of every region form above. The lambdas from the checkpoint's queue
    /// length on are the kept region's, now at the handle's brand.
    #[inline(always)]
    fn commit<'s>(
        this: Ps<'_, 's, 'a, E>,
        checkpoint: &Saved<Parser<'a, E>>,
    ) -> Result<(), ParserFailure<E>> {
        Self::commit_lambdas(this, checkpoint, G::parse_deferred_lambdas)
    }
    #[inline(always)]
    fn commit_lambdas<'s, Q>(
        this: Ps<'_, 's, 'a, E>,
        checkpoint: &Saved<Parser<'a, E>>,
        parse: impl FnOnce(Ps<'_, 's, 'a, E>, QueueMark<'s, Q>) -> Result<(), ParserFailure<E>>,
    ) -> Result<(), ParserFailure<E>> {
        let host = this.host();
        host.state.commit(
            &checkpoint.state,
            || host.fields().4.len(),
            |first| {
                parse(
                    this,
                    QueueMark {
                        len: first,
                        _brand: PhantomData,
                    },
                )
            },
        )
    }
}

impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// C++ `make<T>()`: the same arena request, every member zero (the
    /// value of each default member initializer of the syntax records; the
    /// members C++ leaves indeterminate are zero too).
    #[inline(always)]
    pub(super) fn draft<'s, T: Zeroed + 's>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Result<DraftNode<'s, T>, BadAlloc> {
        this.arena().alloc_zeroed::<T>()
    }

    /// C++ `make<T>(kind, location)` for a node of a family (`Expr`, `Stmt`,
    /// `Decl`): the same arena request, every member zero. The kind and the
    /// location travel with the draft and are written when it is published,
    /// so the record type is checked against a kind that is still a constant
    /// (the check folds away) and no setter can change the head afterwards.
    /// This is the only way a grammar file makes a family node.
    #[inline(always)]
    pub(super) fn node<'s, T: Zeroed + NodeHead + 's>(
        this: &Ps<'_, 's, 'a, E>,
        kind: T::Kind,
        location: u32,
    ) -> Result<Kinded<'s, T>, BadAlloc> {
        Ok(Kinded {
            draft: this.arena().alloc_zeroed::<T>()?,
            kind,
            location,
        })
    }

    /// C++ `make<T>(kind, location)` for a family node that is its base and
    /// one required child (`ParenExpr`), made before the child is parsed:
    /// the arena request is made here, in the C++ order, and the node is
    /// linked only by [`ReservedKinded::complete`] with its child. A
    /// reservation dropped instead (the C++ returns null when the operand
    /// fails) abandons its storage, as the C++ abandons the record, so a
    /// node with a null child is never returned or linked.
    #[inline(always)]
    pub(super) fn reserve_with_child<'s, T, C>(
        this: &Ps<'_, 's, 'a, E>,
        kind: T::Kind,
        location: u32,
    ) -> Result<ReservedKinded<'s, T, C>, BadAlloc>
    where
        T: NodeHead + DerivedNode + 's,
        T::Base: Zeroed,
    {
        Ok(ReservedKinded {
            reserved: this.arena().reserve_with_child::<T, C>()?,
            kind,
            location,
        })
    }

    /// C++ `make<LiteralExpr>(Literal, location)` and its spelling: a
    /// literal token with no string value.
    #[inline(always)]
    pub(super) fn literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut literal = Self::node::<LiteralExpr>(this, ExprKind::Literal, location)?;
        literal.set_spelling(|l| &l.spelling, token.spelling());
        Ok(literal.publish())
    }

    /// C++ `make<StringLiteralExpr>(Literal, location)` with
    /// `has_string_value` and its value (`token.string_value()`), and the
    /// spelling.
    #[inline(always)]
    pub(super) fn string_literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
        value: CountedBytes<'a, FundamentalType, bool>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut string = Self::node::<StringLiteralExpr>(this, ExprKind::Literal, location)?;
        string.set_counted_bytes(|s| &s.value, Some(value));
        let base = string.sub_mut(|s| &s.base_);
        base.set(|l| &l.has_string_value, true);
        base.set_spelling(|l| &l.spelling, token.spelling());
        Ok(string.publish().upcast())
    }

    /// C++ `make<FloatingLiteralExpr>(Literal, location)`: the spelling,
    /// `floating`, the value bits and the type (the token's flags).
    #[inline(always)]
    pub(super) fn floating_literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut literal = Self::node::<FloatingLiteralExpr>(this, ExprKind::Literal, location)?;
        let base = literal.sub_mut(|l| &l.base_);
        base.set_spelling(|l| &l.spelling, token.spelling());
        base.set(|l| &l.floating, true);
        literal.set_link_ref(|l| &l.bits, token.floating_bits());
        literal.set(|l| &l.r#type, FundamentalType(token.flags));
        Ok(literal.publish().upcast())
    }

    /// C++ `make<ImaginaryLiteralExpr>(Literal, location)`: the spelling,
    /// `imaginary`, the component type and value.
    #[inline(always)]
    pub(super) fn imaginary_literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut literal = Self::node::<ImaginaryLiteralExpr>(this, ExprKind::Literal, location)?;
        let base = literal.sub_mut(|l| &l.base_);
        base.set_spelling(|l| &l.spelling, token.spelling());
        base.set(|l| &l.imaginary, true);
        literal.set(|l| &l.component_type, token.imaginary_type());
        literal.set(|l| &l.value, token.imaginary_component());
        Ok(literal.publish().upcast())
    }

    /// C++ `make<BitIntLiteralExpr>(Literal, location)` for a width up to
    /// 64, with the members the two bit-int records share.
    #[inline(always)]
    pub(super) fn bit_int_literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut literal = Self::node::<BitIntLiteralExpr>(this, ExprKind::Literal, location)?;
        fill_bit_int(&mut literal, token);
        Ok(literal.publish().upcast())
    }

    /// C++ `make<WideBitIntLiteralExpr>(Literal, location)` for a width
    /// above 64: the high word, then the shared members.
    #[inline(always)]
    pub(super) fn wide_bit_int_literal_expr<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
        token: &TokenPayload<'a>,
    ) -> Result<Node<'s, LiteralExpr>, BadAlloc> {
        let mut wide = Self::node::<WideBitIntLiteralExpr>(this, ExprKind::Literal, location)?;
        wide.set(|w| &w.high, token.bit_int_high());
        fill_bit_int(wide.sub_mut(|w| &w.base_), token);
        Ok(wide.publish().upcast().upcast())
    }

    /// C++ `make<GenericExpr>(ExprKind::Selection, location)` with its
    /// selection kind written (`begin_generic_selection`): the node is
    /// requested before the selection is parsed, filled as it is parsed
    /// (`base_.control`; `associations` from a frame on
    /// `generic_associations_`) and published when it is complete. A
    /// selection that fails is dropped, as the C++ abandons the record.
    #[inline(always)]
    pub(super) fn generic_selection<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
    ) -> Result<Kinded<'s, GenericExpr>, BadAlloc> {
        let mut expr = Self::node::<GenericExpr>(this, ExprKind::Selection, location)?;
        expr.sub_mut(|g| &g.base_)
            .set(|s| &s.selection, SelectionKind::Generic);
        Ok(expr)
    }

    /// As [`Staged::generic_selection`], for `__builtin_choose_expr`
    /// (`begin_choose_selection`): `base_.control`, `then_expr`, `else_expr`.
    #[inline(always)]
    pub(super) fn choose_selection<'s>(
        this: &Ps<'_, 's, 'a, E>,
        location: u32,
    ) -> Result<Kinded<'s, ChooseExpr>, BadAlloc> {
        let mut expr = Self::node::<ChooseExpr>(this, ExprKind::Selection, location)?;
        expr.sub_mut(|c| &c.base_)
            .set(|s| &s.selection, SelectionKind::Choose);
        Ok(expr)
    }

    /// Notes the statement conflict a name reading found (the C++
    /// `conflicts_.statement = {name, component, category, alternatives}`).
    pub(super) fn set_statement_conflict<'s>(
        this: &Ps<'_, 's, 'a, E>,
        name: RefNode<'s, Name>,
        component: u32,
        category: NameCategory,
        alternatives: u8,
    ) {
        let conflict = StatementConflict::new(name.as_ptr(), component, category, alternatives);
        this.write_snapshot(|f| &f.3, Some(name));
        this.host().state.conflicts().set_statement(conflict);
    }

    /// The identifier of the component the statement conflict was noted at
    /// (C++ `conflicts_.statement.name->components[component]
    /// .identifier()`), or null when no conflict is noted (review K3-1:
    /// the read needs a handle).
    #[inline(always)]
    pub(super) fn statement_conflict_identifier(this: &Ps<'_, '_, 'a, E>) -> *const Identifier {
        let statement = this.cells().conflicts().statement();
        let Some(name) = Self::statement_conflict_name(this) else {
            return ptr::null();
        };
        name.get()
            .components
            .as_slice()
            .get(statement.component as usize)
            .map_or_else(
                || crate::compat::node::index_out_of_bounds(),
                |c| c.identifier_ptr(),
            )
    }

    /// The statement conflict's stored name (C++ `conflicts_.statement.name`)
    /// at the handle's brand, `None` when no conflict is noted: for
    /// `AmbiguousStmt.name`.
    #[inline(always)]
    pub(super) fn statement_conflict_name<'s>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Option<RefNode<'s, Name>> {
        if !this.cells().conflicts().statement().has_name() {
            return None;
        }
        this.read_cell(|f| &f.3)
    }

    /// The C++ `ConflictScope scope(conflicts_)`: saves and clears the
    /// statement conflict, puts it back when dropped.
    ///
    /// The guard borrows for the handle's own lifetime, which inside a
    /// region is the region's brand: a guard made in a region is dropped
    /// before the region ends, so the conflict it puts back (noted before
    /// its creation) is still allocated.
    pub(super) fn conflict_scope<'p>(
        this: &Ps<'p, '_, 'a, E>,
    ) -> (ConflictScope<'p>, CellRestore<'p, Name>) {
        (
            ConflictScope::new(this.cells().conflicts()),
            this.clear_snapshot(|f| &f.3),
        )
    }
}

// The queues (C 6.4; parser_state_h keeps them private). An entry queued
// through a handle of brand 's is valid for 's: its record and run were made
// at 's or kept into it, and a restore truncates the queues to their lengths
// at its region's save. A mark of brand 's, made while that handle is the
// innermost live one, therefore covers only entries of brand 's (or kept into
// it): entries of an enclosing brand lie below the length at the region's
// save, which every mark of the region is at or above, since nothing at 's
// truncates below a mark of 's. Entries left by an earlier root borrow lie
// below every mark of a later root's brand, unless the two brands unified, in
// which case they are of that brand (their records and runs live as long).
impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// C++ `deferred_.size()` as a mark (`auto first = deferred_.size()`).
    #[inline(always)]
    pub(super) fn deferred_mark<'s>(this: &Ps<'_, 's, 'a, E>) -> QueueMark<'s, BodyQueue> {
        QueueMark {
            len: Self::deferred_len(this),
            _brand: PhantomData,
        }
    }

    /// C++ `deferred_.size()`.
    #[inline(always)]
    pub(super) fn deferred_len(this: &Ps<'_, '_, 'a, E>) -> usize {
        this.runs(|f| &f.6).len()
    }

    /// The C++ capture of a skipped body in `defer_function_body`: notes the
    /// position, retains the stream, runs `skip` (C++ `skip_function_body`)
    /// and, when it skipped a body, captures the tokens from the position to
    /// here into the run arena; then releases the stream. An error from
    /// `skip` returns at once, without the release (C++: an exception skips
    /// it, and ends the parse).
    pub(super) fn capture_run<'s>(
        this: &mut Ps<'_, 's, 'a, E>,
        skip: impl FnOnce(Ps<'_, 's, 'a, E>) -> Result<bool, ParserFailure<E>>,
    ) -> Result<Option<BodyRun<'s, 'a>>, ParserFailure<E>> {
        let state = this.cells();
        let begin = state.tokens().position();
        state.tokens().retain();
        let skipped = skip(this.rb())?;
        let mut run = None;
        if skipped {
            let end = state.tokens().position();
            let runs = this.runs(|f| &f.6);
            run = Some(state.stream_ref().capture(begin, end, &runs)?);
        }
        state.tokens().release();
        Ok(run)
    }

    /// The end of C++ `defer_function_body`: clears the body's late members
    /// and queues it (`deferred_.push(DeferredBody{target, tokens, scope,
    /// allow_ctor_initializer})`).
    pub(super) fn defer_body<'s>(
        this: &Ps<'_, 's, 'a, E>,
        entry: QueuedBody<'s, 'a>,
    ) -> Result<(), BadAlloc> {
        entry.target.fill_ref(|b| &b.ctor_initializer, None);
        entry.target.fill_child(|b| &b.body, None);
        entry.target.fill_child(|b| &b.try_block, None);
        let raw = DeferredBody {
            scope: entry.scope,
            allow_ctor_initializer: entry.allow_ctor_initializer,
        };
        this.runs(|f| &f.6).push(&entry.target, &entry.run, raw)
    }

    /// C++ `deferred_[index]` in `parse_deferred_bodies(first)`: the entry at
    /// `index`, which must lie at or past `from` and below the queue's
    /// length (else the program stops: the C++ would read an entry of an
    /// enclosing parse, or past the end). The entry stays queued (C++ copies
    /// it); a second take gives a second token of the same brand.
    #[inline(always)]
    pub(super) fn deferred_take<'s>(
        this: &Ps<'_, 's, 'a, E>,
        from: &QueueMark<'s, BodyQueue>,
        index: usize,
    ) -> QueuedBody<'s, 'a> {
        if index < from.len {
            queue_index_below_mark();
        }
        let (target, run, raw) = this.runs(|f| &f.6).get(index);
        QueuedBody {
            target,
            run,
            scope: raw.scope,
            allow_ctor_initializer: raw.allow_ctor_initializer,
        }
    }

    /// C++ `deferred_.truncate(first)` at the end of `parse_deferred_bodies`.
    #[inline(always)]
    pub(super) fn deferred_truncate<'s>(this: &Ps<'_, 's, 'a, E>, to: QueueMark<'s, BodyQueue>) {
        this.runs(|f| &f.6).truncate(to.len)
    }

    /// C++ `tokens_.push_run(entry.tokens); .. tokens_.pop_run();` around the
    /// parse of a deferred body: `body` reads the run's tokens. The run is
    /// popped when `body` returns, on an error and on unwind (C++ pops on
    /// the ordinary path only; an error ends the parse there).
    pub(super) fn with_replayed_run<'s, R>(
        this: &mut Ps<'_, 's, 'a, E>,
        run: &BodyRun<'s, 'a>,
        body: impl FnOnce(Ps<'_, 's, 'a, E>) -> R,
    ) -> Result<R, BadAlloc> {
        struct Pop<'p, 'a, E: ParserThrown>(&'p ParserState<'a, E>);
        impl<E: ParserThrown> Drop for Pop<'_, '_, E> {
            #[inline(always)]
            fn drop(&mut self) {
                self.0.stream_ref().pop_run();
            }
        }
        let state = this.cells();
        this.with_replay(
            |f| &f.6,
            &state.replay_,
            run,
            |p| {
                state
                    .stream_ref()
                    .push_run(TokenRun::new(run.len(), run.origin()))?;
                let _pop = Pop(state);
                Ok(body(p))
            },
        )
    }

    /// C++ parse_class_body's `runs = runs_.mark()` .. `runs_.rewind(runs)`
    /// (request S-9): `body` runs with the token-run arena's mark taken
    /// before it; when it returns `Ok((value, true))` (the outermost class,
    /// its deferred bodies parsed, the peak noted) the arena is rewound to
    /// the mark, else nothing is. The rewind stops the program unless the
    /// deferred queue is back at its length at the mark (C++
    /// parse_deferred_bodies truncates it there) and the stream replays as
    /// many runs as then: else a queued or replayed run would be freed. A
    /// run handle made before the rewind is refused afterwards (BodyRun).
    pub(super) fn run_scope<'s, R, X>(
        this: &mut Ps<'_, 's, 'a, E>,
        body: impl FnOnce(Ps<'_, 's, 'a, E>) -> Result<(R, bool), X>,
    ) -> Result<R, X> {
        this.with_run_scope(|f| &f.6, body)
    }

    /// C++ read_statement's `shared` list (item B.5): `body` runs with the
    /// state's shared-bodies cell naming a fresh list, which the lambda
    /// commits of its readings ([`Staged::reading`]) fill and search. The
    /// previous list is put back when `body` returns, on an error and on
    /// unwind (C++ stores it back on the ordinary path only), and the list
    /// is dropped after that. Entries that a commit below a speculation
    /// boundary adds inside a reading lose their body when a region open at
    /// that commit is restored (RegionEntry::SharedBody), so every body the
    /// list still names is allocated while the list lives.
    pub(super) fn with_shared_bodies<'s, R>(
        this: &mut Ps<'_, 's, 'a, E>,
        body: impl FnOnce(Ps<'_, 's, 'a, E>, &SharedReadings<'s>) -> R,
    ) -> R {
        this.with_shared_list(
            |f| &f.5,
            |p| {
                body(
                    p,
                    &SharedReadings {
                        _brand: PhantomData,
                    },
                )
            },
        )
    }

    /// C++ `lambdas_.size()` as a mark (`auto first = lambdas_.size();` before
    /// a direct `parse_deferred_lambdas(first)`, which a lane makes through
    /// `G::parse_deferred_lambdas(this, mark)`; step K item D). The mark is
    /// the queue's length now, read through the handle: every entry pushed
    /// after it while the handle lives is pushed through it or by a region
    /// kept into it (a rewound region's entries are truncated by its
    /// restore), so the mark meets [`QueueMark`]'s invariant as a commit's
    /// mark does (review K2-5 forbade marks of any other length).
    #[inline(always)]
    pub(super) fn lambda_mark<'s>(this: &Ps<'_, 's, 'a, E>) -> QueueMark<'s, LambdaQueue> {
        QueueMark {
            len: this.queue_len(|f| &f.4),
            _brand: PhantomData,
        }
    }

    /// C++ `lambdas_[index]` in `parse_deferred_lambdas(first)` (item E):
    /// the entry at `index`, which must lie at or past `from` and below the
    /// queue's length (else the program stops: the C++ would read an entry
    /// of an enclosing commit, or past the end). The entry stays queued
    /// (C++ copies it).
    #[inline(always)]
    pub(super) fn lambda_take<'s, Q: LambdaMarks>(
        this: &Ps<'_, 's, 'a, E>,
        from: &QueueMark<'s, Q>,
        index: usize,
    ) -> QueuedLambda<'s, 'a> {
        if index < from.len {
            queue_index_below_mark();
        }
        let (lambda, raw) = this.queue_get(|f| &f.4, index);
        QueuedLambda {
            lambda,
            begin: raw.begin,
            end: raw.end,
            scope: raw.scope,
            log: raw.log,
            definite_type: raw.definite_type,
            special_member_clause: raw.special_member_clause,
        }
    }

    /// C++ `lambdas_.resize(first)` at the end of `parse_deferred_lambdas`.
    #[inline(always)]
    pub(super) fn lambda_truncate<'s, Q: LambdaMarks>(
        this: &Ps<'_, 's, 'a, E>,
        to: QueueMark<'s, Q>,
    ) {
        this.queue_truncate(|f| &f.4, to.len)
    }

    /// C++ `shared = shared_bodies_; shared_bodies_ = nullptr; ..
    /// shared_bodies_ = shared;` around the loop of
    /// `parse_deferred_lambdas(first)` (item E): `body` runs with the cell
    /// null (statements inside the lambda bodies share their own) and the
    /// list the cell held in its window. The cell is put back when `body`
    /// returns, on an error and on unwind (C++ on the ordinary path only).
    pub(super) fn with_lambda_window<'s, Q: LambdaMarks, R>(
        this: &mut Ps<'_, 's, 'a, E>,
        _from: &QueueMark<'s, Q>,
        body: impl for<'w, 'v> FnOnce(Ps<'_, 's, 'a, E>, &mut LambdaWindow<'w, 'v, 's>) -> R,
    ) -> R {
        this.with_window(
            |f| &f.5,
            Q::LOGGED,
            |p, shared| body(p, &mut LambdaWindow { shared, next: 0 }),
        )
    }

    /// The values C++ `parse_lambda_expression` reads into a `DeferredLambda`
    /// before it skips the body: the position, the scope log's mark,
    /// `definite_type_` and `special_member_clause_`.
    #[inline(always)]
    pub(super) fn lambda_start(this: &Ps<'_, '_, 'a, E>) -> LambdaStart {
        let state = &this.host().state;
        LambdaStart {
            begin: state.tokens().position(),
            log: state.scopes().log_mark(),
            definite_type: state.definite_type_.get(),
            special_member_clause: state.special_member_clause_.get(),
        }
    }

    /// The end of C++ `parse_lambda_expression`'s deferral: notes the
    /// position after the skipped body, queues the lambda (`lambdas_.push`)
    /// and clears its body, which the commit of the region fills.
    pub(super) fn defer_lambda<'s>(
        this: &Ps<'_, 's, 'a, E>,
        start: LambdaStart,
        lambda: LateRecord<'s, LambdaExpr>,
        scope: ScopeRef<'a>,
    ) -> Result<(), BadAlloc> {
        let state = &this.host().state;
        let raw = DeferredLambda {
            begin: start.begin,
            end: state.tokens().position(),
            scope,
            log: start.log,
            definite_type: start.definite_type,
            special_member_clause: start.special_member_clause,
        };
        this.queue_push(|f| &f.4, &lambda, raw)?;
        lambda.fill_child(|l| &l.body, None);
        Ok(())
    }
}

#[cold]
#[inline(never)]
fn queue_index_below_mark() -> ! {
    panic!("queue entry taken below the mark it was taken from")
}

impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// C++ `leading_attributes_`: the leading attributes of the declaration
    /// being parsed, as the innermost `with_leading_attributes` set them.
    #[inline(always)]
    pub(super) fn leading_attributes<'s>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Option<RefNode<'s, Attribute>> {
        this.read_cell(|f| &f.0)
    }

    /// The C++ `LeadingAttributes` scope: `attributes` are the leading
    /// attributes while `body` runs; the value found is put back afterwards
    /// (also on unwind).
    #[inline(always)]
    pub(super) fn with_leading_attributes<'s, R>(
        this: &mut Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
        body: impl FnOnce(Ps<'_, 's, 'a, E>) -> R,
    ) -> R {
        this.with_cell(|f| &f.0, attributes, body)
    }

    /// C++ `template_head_`: the parameter list of the innermost template
    /// declaration being parsed, as `with_template_head` set it.
    #[inline(always)]
    pub(super) fn template_head<'s>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Option<RefNode<'s, TemplateParameterList>> {
        this.read_cell(|f| &f.1)
    }

    /// The scope of C++ parse_template_declaration's `template_head_`:
    /// `head` while `body` runs, the value found put back afterwards (also
    /// on unwind).
    #[inline(always)]
    pub(super) fn with_template_head<'s, R>(
        this: &mut Ps<'_, 's, 'a, E>,
        head: Option<RefNode<'s, TemplateParameterList>>,
        body: impl FnOnce(Ps<'_, 's, 'a, E>) -> R,
    ) -> R {
        this.with_cell(|f| &f.1, head, body)
    }

    /// C++ `pending_attributes_`: written in one function and consumed in
    /// another, across region boundaries, and not in the checkpoint.
    #[inline(always)]
    pub(super) fn pending_attributes<'s>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Option<RefNode<'s, Attribute>> {
        this.read_cell(|f| &f.2)
    }

    /// Stores C++ `pending_attributes_`.
    #[inline(always)]
    pub(super) fn set_pending_attributes<'s>(
        this: &Ps<'_, 's, 'a, E>,
        attributes: Option<RefNode<'s, Attribute>>,
    ) {
        this.pending_writer(|f| &f.2).set(attributes);
    }

    /// C++ `pending_attributes_` read and then cleared.
    #[inline(always)]
    pub(super) fn take_pending_attributes<'s>(
        this: &Ps<'_, 's, 'a, E>,
    ) -> Option<RefNode<'s, Attribute>> {
        let attributes = Self::pending_attributes(this);
        Self::set_pending_attributes(this, None);
        attributes
    }

    /// C++ `attribute->next = pending_attributes_; pending_attributes_ =
    /// attribute;` (parse_decl_specifiers' `_Noreturn`, request S-5): the
    /// attribute is published with the pending list behind it and becomes
    /// its head.
    pub(super) fn prepend_pending<'s>(
        this: &Ps<'_, 's, 'a, E>,
        mut attribute: DraftNode<'s, Attribute>,
    ) -> RefNode<'s, Attribute> {
        attribute.set_ref_cell(|a| &a.next, Self::pending_attributes(this));
        let node = attribute.publish_ref();
        Self::set_pending_attributes(this, Some(node));
        node
    }

    /// C++ `*tail = pending_attributes_; pending_attributes_ = list;` for
    /// the chain's `list` and `tail` (parse_class_or_enum_specifier's class
    /// attributes, request S-5): the pending list goes behind the chain,
    /// whose head (the pending list itself, for an empty chain) becomes the
    /// pending list.
    pub(super) fn prepend_pending_chain<'s>(
        this: &Ps<'_, 's, 'a, E>,
        mut chain: AttributeChain<'s>,
    ) {
        chain.link(Self::pending_attributes(this));
        Self::set_pending_attributes(this, chain.head);
    }

    /// C++ `Attribute** link = &pending_attributes_;` (parse_decl_specifiers'
    /// `added`, request S-5).
    #[inline(always)]
    pub(super) fn pending_link<'s>(_this: &Ps<'_, 's, 'a, E>) -> AttributeLink<'s> {
        AttributeLink { holder: None }
    }

    /// C++ `attribute->next` (request S-5): the value of the latest deferred
    /// store into the member ([`Self::tail_chain`]), else the member. Every
    /// walk over a chain that can hold an older holder of a deferred store
    /// reads through it while the region is open; a plain `.next` read sees
    /// the value from before the store.
    #[inline(always)]
    pub(super) fn attribute_next<'s>(
        this: &Ps<'_, 's, 'a, E>,
        attribute: RefNode<'s, Attribute>,
    ) -> Option<RefNode<'s, Attribute>> {
        this.linked(attribute, |a| &a.next)
    }

    /// C++ `attribute->next = value`, through the same pending stores
    /// that `attribute_next` reads.
    #[inline(always)]
    pub(super) fn store_attribute_next<'s>(
        this: &Ps<'_, 's, 'a, E>,
        holder: RefNode<'s, Attribute>,
        value: Option<RefNode<'s, Attribute>>,
    ) -> Result<(), ParserFailure<E>> {
        this.store_link(holder, |a| &a.next, value)?;
        Ok(())
    }

    /// C++ `*link = value` before an attribute is re-linked elsewhere.
    #[inline(always)]
    pub(super) fn store_link<'s>(
        this: &Ps<'_, 's, 'a, E>,
        link: &AttributeLink<'s>,
        value: Option<RefNode<'s, Attribute>>,
    ) -> Result<(), ParserFailure<E>> {
        match link.holder {
            Some(holder) => Self::store_attribute_next(this, holder, value)?,
            None => Self::set_pending_attributes(this, value),
        }
        Ok(())
    }

    /// C++ `*link`: the pending list's head, or the holder's `next`.
    #[inline(always)]
    pub(super) fn link_value<'s>(
        this: &Ps<'_, 's, 'a, E>,
        link: &AttributeLink<'s>,
    ) -> Option<RefNode<'s, Attribute>> {
        match link.holder {
            Some(holder) => Self::attribute_next(this, holder),
            None => Self::pending_attributes(this),
        }
    }

    /// C++ `while (*link != nullptr) link = &(*link)->next;`.
    pub(super) fn link_to_end<'s>(this: &Ps<'_, 's, 'a, E>, link: &mut AttributeLink<'s>) {
        let mut at = Self::link_value(this, link);
        while let Some(attribute) = at {
            link.holder = Some(attribute);
            at = Self::attribute_next(this, attribute);
        }
    }

    /// C++ `Attribute* tail = head; while (tail->next) tail = tail->next;`
    /// and then `&tail->next`: the link at the end of the list from `head`
    /// (a caller's leading attributes), walked through
    /// [`Self::attribute_next`].
    pub(super) fn link_end_of<'s>(
        this: &Ps<'_, 's, 'a, E>,
        head: RefNode<'s, Attribute>,
    ) -> AttributeLink<'s> {
        let mut link = AttributeLink { holder: Some(head) };
        Self::link_to_end(this, &mut link);
        link
    }

    /// Test the direct tail case independently. A tail that may outlive
    /// this brand needs the deferred store handled by `tail_chain`.
    #[cfg(test)]
    pub(super) fn link_chain<'s>(
        this: &Ps<'_, 's, 'a, E>,
        link: &AttributeLink<'s>,
    ) -> Option<AttributeChain<'s>> {
        let mut end = *link;
        Self::link_to_end(this, &mut end);
        match end.holder {
            None => Some(Self::pending_chain(this)),
            Some(holder) => {
                // Checked first, so that a None makes no entry.
                if !this.host().stage().allocated_in_innermost(holder.as_ptr()) {
                    return None;
                }
                match this.tail_link(holder, |a| &a.next) {
                    Ok(TailLink::Fill(tail)) => Some(AttributeChain::from_parts(None, Some(tail))),
                    _ => None,
                }
            }
        }
    }

    /// The chain that appends at the state's pending cell (an empty pending
    /// list).
    #[inline(always)]
    fn pending_chain<'s>(this: &Ps<'_, 's, 'a, E>) -> AttributeChain<'s> {
        AttributeChain {
            head: None,
            tail: None,
            pending: Some(this.pending_writer(|f| &f.2)),
            deferred: None,
        }
    }

    /// Append where C++ collect_attributes writes through the current link.
    /// At the `next` of an attribute allocated before the innermost
    /// open region the chain's head stores are deferred in the stage core
    /// (C++ stores them into that `next` at once): the close of the region
    /// that keeps it makes the store where it is sound, a restore drops it,
    /// and until then [`Self::attribute_next`] (and every link read here)
    /// sees it.
    pub(super) fn tail_chain<'s>(
        this: &Ps<'_, 's, 'a, E>,
        link: &AttributeLink<'s>,
    ) -> Result<AttributeChain<'s>, ParserFailure<E>> {
        let mut end = *link;
        Self::link_to_end(this, &mut end);
        let Some(holder) = end.holder else {
            return Ok(Self::pending_chain(this));
        };
        Ok(match this.tail_link(holder, |a| &a.next)? {
            TailLink::Fill(tail) => AttributeChain::from_parts(None, Some(tail)),
            TailLink::Deferred(head) => AttributeChain {
                head: None,
                tail: None,
                pending: None,
                deferred: Some(head),
            },
        })
    }

    /// C++ `while (*link) { a = *link; if (take(a)) *link = a->next; else
    /// link = &a->next; }` from `link` (type_attributes on parse_decl_specifiers'
    /// `*added`, request S-5): each attribute `take` accepts is unlinked (it
    /// keeps its own `next`), the pending cell being stored when the link
    /// is the cell, and a holder's `next` through the stage core's
    /// `unlink_next` (a deferred store at either attribute stays deferred).
    /// Links are read through [`Self::attribute_next`]. An error from
    /// `take` stops the walk there, the current attribute kept.
    pub(super) fn link_remove<'s, X: From<BadAlloc>>(
        this: &Ps<'_, 's, 'a, E>,
        link: &AttributeLink<'s>,
        mut take: impl FnMut(RefNode<'s, Attribute>) -> Result<bool, X>,
    ) -> Result<(), X> {
        let mut prev = link.holder;
        let mut at = Self::link_value(this, link);
        while let Some(cur) = at {
            let next = Self::attribute_next(this, cur);
            if take(cur)? {
                match prev {
                    Some(p) => {
                        this.unlink_next(p, |a| &a.next)?;
                    }
                    None => Self::set_pending_attributes(this, next),
                }
            } else {
                prev = Some(cur);
            }
            at = next;
        }
        Ok(())
    }
}

/// C++ an attribute list built through a tail pointer
/// (`Attribute** tail = &list; .. *tail = attribute; tail = &attribute->next;`),
/// at one brand (contract 6.6).
///
/// Every attribute is appended with the token for its own `next` member,
/// made when it is published at the chain's brand, so a link never runs
/// from an attribute to one that a region allocated after it: the chain is
/// invariant in `'s` and not `Copy`, and an append inside a region to a
/// chain of an enclosing brand does not type-check. The C++ makes such
/// appends (a declaration tried in a `Tentative` extends the caller's
/// leading attributes; `pending_attributes_` is extended by
/// parse_decl_specifiers). A lane keeps the region's attributes in a chain
/// of the region's brand, lifts it with the region's `Kept` value
/// (`into_parts` / `from_parts` with `(Option<LiftRefNode<Attribute>>,
/// Option<LiftLateFill<Attribute>>)`), and appends it to the enclosing chain
/// with `append_chain` afterwards. A rewound region then leaves the enclosing
/// chain as it was, where the C++ leaves its last `next` pointing into the
/// rewound storage. Readers inside the region see the two chains as two
/// segments.
pub(super) struct AttributeChain<'s> {
    head: Option<RefNode<'s, Attribute>>,
    tail: Option<LateFill<'s, Attribute>>,
    /// Request S-5: the state's pending cell when this chain appends at it
    /// (C++ `collect_attributes(pending_attributes_)` on an empty pending
    /// list, from [`Staged::tail_chain`]): every store of the head is also
    /// a store of the cell, at the time of the C++ store. Only stored to,
    /// never read through (a read of the cell takes a handle,
    /// [`Staged::link_value`]).
    pending: Option<PendingWriter<'s, Attribute>>,
    /// Request S-5: the deferred store when this chain appends behind an
    /// attribute allocated before the innermost open region
    /// ([`Staged::tail_chain`]): every store of the head is also a store of
    /// the deferred link, at the time of the C++ store.
    deferred: Option<DeferredHead<'s, Attribute>>,
}

impl<'s> AttributeChain<'s> {
    /// An empty chain (C++ `Attribute* list = nullptr; Attribute** tail = &list;`).
    #[inline(always)]
    pub(super) const fn new() -> Self {
        Self {
            head: None,
            tail: None,
            pending: None,
            deferred: None,
        }
    }

    /// The first attribute (C++ `list`).
    #[inline(always)]
    pub(super) fn head(&self) -> Option<RefNode<'s, Attribute>> {
        self.head
    }

    #[inline(always)]
    pub(super) fn is_empty(&self) -> bool {
        self.head.is_none()
    }

    /// Publishes `attribute` and links it at the end (C++ `*tail = node;
    /// tail = &node->next;`). The attribute's own `next` is whatever its
    /// draft holds (null for a fresh attribute) until the next append.
    #[inline(always)]
    pub(super) fn append(&mut self, attribute: DraftNode<'s, Attribute>) -> RefNode<'s, Attribute> {
        let (node, next) = attribute.publish_ref_late(|a| &a.next);
        self.link(Some(node));
        self.tail = Some(next);
        node
    }

    /// Links `other` at the end and continues from its tail (C++
    /// `*tail = other; tail = other_tail;`); nothing for an empty `other`.
    #[inline(always)]
    pub(super) fn append_chain(&mut self, other: AttributeChain<'s>) {
        if other.head.is_some() {
            self.link(other.head);
            self.tail = other.tail;
        }
    }

    /// The head and the tail token, to lift with a kept region's value. A
    /// chain that stores the state's pending cell or a deferred link (S-5)
    /// gives that up: a chain from the parts stores its own head only.
    #[inline(always)]
    pub(super) fn into_parts(
        self,
    ) -> (
        Option<RefNode<'s, Attribute>>,
        Option<LateFill<'s, Attribute>>,
    ) {
        (self.head, self.tail)
    }

    /// A chain from `into_parts`' pieces (after a lift). Any pair is sound;
    /// a tail that is not the head's last attribute's `next` makes a chain
    /// the C++ would not build.
    #[inline(always)]
    pub(super) fn from_parts(
        head: Option<RefNode<'s, Attribute>>,
        tail: Option<LateFill<'s, Attribute>>,
    ) -> Self {
        Self {
            head,
            tail,
            pending: None,
            deferred: None,
        }
    }

    /// The mark at the chain's end now (C++ `Attribute** before = tail;`),
    /// for [`Self::for_each_since`]. The chain keeps only its tail member's
    /// token, so the mark walks from the head to the last attribute: one
    /// step per attribute already in the chain (none for an empty one).
    pub(super) fn mark(&self) -> ChainMark<'s> {
        if self.tail.is_none() {
            // No tail: the next append replaces the head, so every
            // attribute appended from here on is reached from the head.
            return ChainMark { last: None };
        }
        let mut last = self.head;
        while let Some(next) = last.and_then(|at| at.get().next.get()) {
            last = Some(next);
        }
        ChainMark { last }
    }

    /// Visits each attribute appended after `mark`, in chain order (C++
    /// `for (Attribute* a = *before; a; a = a->next)`). The flags written
    /// after publication (`on_type`, `c_declarator_prefix`) are cells, set
    /// through the `&Attribute`.
    pub(super) fn for_each_since(
        &self,
        mark: &ChainMark<'s>,
        mut visit: impl FnMut(&'s Attribute),
    ) {
        let mut at = match mark.last {
            Some(last) => last.get().next.get(),
            None => self.head,
        };
        while let Some(node) = at {
            let attribute = node.get();
            visit(attribute);
            at = attribute.next.get();
        }
    }

    /// Visits every attribute of the chain from its head, in order.
    pub(super) fn for_each(&self, visit: impl FnMut(&'s Attribute)) {
        self.for_each_since(&ChainMark { last: None }, visit);
    }

    /// C++ `while (a) { cur = a; a = a->next; if (pick(cur)) { cur->next =
    /// *list; *list = cur; } }`, with `*list` this chain and `a` the
    /// attributes of `from`: each one `pick` accepts moves to the front (so
    /// the picked ones end up in reverse order), and the rest are dropped
    /// (their `next` members keep their targets, as the C++ leaves them).
    /// Each `next` is read before the attribute is relinked. When this chain
    /// is empty at the first pick, its tail becomes that attribute's `next`
    /// (where the C++ walk to the end of `*list` for a later append stops).
    pub(super) fn prepend_picked<E: ParserThrown>(
        &mut self,
        this: &Ps<'_, 's, '_, E>,
        from: FreshAttributes<'s>,
        mut pick: impl FnMut(&Attribute) -> bool,
    ) {
        let AttributeChain { head, .. } = from.0;
        let mut a = head;
        while let Some(cur) = a {
            a = cur.get().next.get();
            if pick(cur.get()) {
                let mut next = this.late_record(cur).must().member_fill(|a| &a.next);
                next.fill(self.head);
                if self.head.is_none() {
                    self.tail = Some(next);
                }
                self.set_head(Some(cur));
            }
        }
    }

    /// C++ `for (a = from; a; a = following) { following = a->next; if
    /// (pick(a)) { a->next = nullptr; *link = a; link = &a->next; } }`, with
    /// `link` this chain's end (request S-13, parse_enum_specifier's filter
    /// into `specifier->attributes`): each attribute `pick` accepts is
    /// unlinked from the rest and appended, in order; the others are dropped
    /// (their `next` members keep their targets, as the C++ leaves them).
    /// The in-order counterpart of [`Self::prepend_picked`].
    pub(super) fn append_picked<E: ParserThrown>(
        &mut self,
        this: &Ps<'_, 's, '_, E>,
        from: FreshAttributes<'s>,
        mut pick: impl FnMut(&Attribute) -> bool,
    ) {
        let AttributeChain { head, .. } = from.0;
        let mut a = head;
        while let Some(cur) = a {
            a = cur.get().next.get();
            if pick(cur.get()) {
                let mut next = this.late_record(cur).must().member_fill(|a| &a.next);
                next.fill(None);
                self.link(Some(cur));
                self.tail = Some(next);
            }
        }
    }

    /// The chain whose list `member` now holds (C++
    /// `collect_attributes(&specifier->attributes)` after the specifier took
    /// this chain's list, request S-13): appends continue at the chain's
    /// tail, or at the member itself while the chain is empty. That is
    /// where the C++ walk from the member ends as long as the member holds
    /// this chain's head (stored before publication) and nothing relinked
    /// the list since; the store is sound for any member token.
    pub(super) fn into_member(self, member: LateFill<'s, Attribute>) -> AttributeChain<'s> {
        let tail = match self.tail {
            Some(tail) => tail,
            None => member,
        };
        AttributeChain {
            head: self.head,
            tail: Some(tail),
            pending: None,
            deferred: None,
        }
    }

    /// Unlinks each attribute after `mark` that `take` accepts, in chain
    /// order (C++ `while (*link) { if (take(*link)) *link = (*link)->next;
    /// else link = &(*link)->next; }` from the mark's link): a removed
    /// attribute keeps its own `next`. The tail stays at the last attribute
    /// kept, moving back only when the tail's own attribute is removed. An
    /// error from `take` stops the walk there, the current attribute kept.
    pub(super) fn remove_since<X, E: ParserThrown>(
        &mut self,
        this: &Ps<'_, 's, '_, E>,
        mark: &ChainMark<'s>,
        mut take: impl FnMut(RefNode<'s, Attribute>) -> Result<bool, X>,
    ) -> Result<(), X> {
        let tail_slot = self.tail.as_ref().map(LateFill::as_raw_slot);
        let mut prev = mark.last;
        let mut at = match prev {
            Some(last) => last.get().next.get(),
            None => self.head,
        };
        while let Some(cur) = at {
            let next = cur.get().next.get();
            if take(cur)? {
                match prev {
                    Some(p) => this.late_record(p).must().fill_ref(|a| &a.next, next),
                    None => self.set_head(next),
                }
                if tail_slot == Some(cur.get().next.as_ptr()) {
                    self.tail = prev.map(|p| this.late_record(p).must().member_fill(|a| &a.next));
                }
            } else {
                prev = Some(cur);
            }
            at = next;
        }
        Ok(())
    }

    /// [`Self::remove_since`] from the head.
    pub(super) fn remove_all<X, E: ParserThrown>(
        &mut self,
        this: &Ps<'_, 's, '_, E>,
        take: impl FnMut(RefNode<'s, Attribute>) -> Result<bool, X>,
    ) -> Result<(), X> {
        self.remove_since(this, &ChainMark { last: None }, take)
    }

    #[inline(always)]
    fn link(&mut self, node: Option<RefNode<'s, Attribute>>) {
        match &mut self.tail {
            Some(tail) => tail.fill(node),
            None => self.set_head(node),
        }
    }

    /// Stores the head (C++ `list = node`), and the state's pending cell or
    /// the deferred link when the chain appends at one (S-5).
    #[inline(always)]
    fn set_head(&mut self, node: Option<RefNode<'s, Attribute>>) {
        self.head = node;
        if let Some(deferred) = &self.deferred {
            deferred.set(node);
        }
        if let Some(cell) = &self.pending {
            cell.set(node);
        }
    }
}

/// A place in an [`AttributeChain`], from [`AttributeChain::mark`].
#[derive(Clone, Copy)]
pub(super) struct ChainMark<'s> {
    /// The chain's last attribute at the mark; `None` when the chain had no
    /// tail (every attribute reached from the head is after the mark).
    last: Option<RefNode<'s, Attribute>>,
}

/// An attribute chain built only by its own appends (no `from_parts`): each
/// attribute in it was published at `'s` exactly by [`Self::append`].
/// Only such a chain gives up
/// its attributes to [`AttributeChain::prepend_picked`], which relinks their
/// `next` members (a chain from parts may hold a node of a longer-lived
/// record). A collect whose attributes are then picked from (C++ a local
/// `Attribute* a = nullptr; collect_attributes(&a);`) uses one.
pub(super) struct FreshAttributes<'s>(AttributeChain<'s>);

impl<'s> FreshAttributes<'s> {
    #[inline(always)]
    pub(super) const fn new() -> Self {
        Self(AttributeChain::new())
    }

    #[inline(always)]
    pub(super) fn head(&self) -> Option<RefNode<'s, Attribute>> {
        self.0.head
    }

    #[inline(always)]
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// As [`AttributeChain::append`].
    #[inline(always)]
    pub(super) fn append(&mut self, attribute: DraftNode<'s, Attribute>) -> RefNode<'s, Attribute> {
        self.0.append(attribute)
    }

    /// The attributes as an ordinary chain.
    #[inline(always)]
    pub(super) fn into_chain(self) -> AttributeChain<'s> {
        self.0
    }
}

/// C++ `Attribute**` into an attribute list (request S-5): the state's
/// pending cell ([`Staged::pending_link`]) or the `next` member of an
/// attribute ([`Staged::link_end_of`], and every step of
/// [`Staged::link_to_end`]). Reads and stores through it take a handle
/// ([`Staged::link_value`], [`Staged::tail_chain`],
/// [`Staged::link_remove`]).
#[derive(Clone, Copy)]
pub(super) struct AttributeLink<'s> {
    /// The attribute whose `next` the link is; `None` for the pending cell.
    holder: Option<RefNode<'s, Attribute>>,
}

impl<'s> AttributeLink<'s> {
    /// C++ `&attribute->next`, without walking the rest of the list.
    #[inline(always)]
    pub(super) fn next_of(holder: RefNode<'s, Attribute>) -> Self {
        Self {
            holder: Some(holder),
        }
    }
}

/// A family node under construction: the draft with the head it will be
/// published with. The draft's setters apply through it.
pub(super) struct Kinded<'s, T: NodeHead> {
    draft: DraftNode<'s, T>,
    kind: T::Kind,
    location: u32,
}

impl<'s, T: NodeHead> std::ops::Deref for Kinded<'s, T> {
    type Target = DraftNode<'s, T>;
    #[inline(always)]
    fn deref(&self) -> &DraftNode<'s, T> {
        &self.draft
    }
}

impl<'s, T: NodeHead> std::ops::DerefMut for Kinded<'s, T> {
    #[inline(always)]
    fn deref_mut(&mut self) -> &mut DraftNode<'s, T> {
        &mut self.draft
    }
}

impl<'s, T: NodeHead> Kinded<'s, T> {
    /// Links the node as the record type its kind names.
    #[inline(always)]
    pub(super) fn publish(mut self) -> Node<'s, T>
    where
        T: DerivedNode,
    {
        self.draft.set_head(self.kind, self.location);
        self.draft.publish_derived()
    }

    /// [`Kinded::publish`] with the token for the record `member` names,
    /// whose cell members are written after the node is linked (C 6.5: a
    /// `LambdaExpr` queued at a region's commit with `|l| l`, a declaration's
    /// inline `FunctionBody` with `|d| &d.body`; `LateRecord::fill_child` /
    /// `fill_ref`).
    #[inline(always)]
    pub(super) fn publish_late<R: 's>(
        mut self,
        member: impl for<'h> FnOnce(&'h T) -> &'h R,
    ) -> (Node<'s, T>, LateRecord<'s, R>)
    where
        T: DerivedNode,
    {
        self.draft.set_head(self.kind, self.location);
        self.draft.publish_derived_late(member)
    }

    /// Links a node that is the bare head of its family (C++ `make<Stmt>`
    /// for a kind with no record of its own).
    #[inline(always)]
    pub(super) fn publish_bare(mut self) -> Node<'s, T>
    where
        T: crate::compat::ast_node::AstNode<Level = crate::compat::ast_node::Root>,
    {
        self.draft.set_head(self.kind, self.location);
        self.draft.publish_bare()
    }
}

/// The members a `_BitInt` literal's two records share (C++ the writes
/// after either `make`): the spelling, `bit_int`, width, signedness, low word.
#[inline(always)]
fn fill_bit_int<'s, 'a: 's>(
    literal: &mut crate::compat::node::DraftVal<'s, BitIntLiteralExpr>,
    token: &TokenPayload<'a>,
) {
    let base = literal.sub_mut(|l| &l.base_);
    base.set_spelling(|l| &l.spelling, token.spelling());
    base.set(|l| &l.bit_int, true);
    literal.set(|l| &l.width, token.bit_int_width());
    literal.set(
        |l| &l.is_unsigned,
        token.flags & kUnsignedBitIntLiteral != 0,
    );
    literal.set(|l| &l.low, token.bit_int_low());
}

/// A family node reserved before its one child exists
/// ([`Staged::reserve_with_child`]): the storage and the head it will be
/// published with. Completed once, or dropped.
pub(super) struct ReservedKinded<'s, T: NodeHead, C> {
    reserved: ReservedWithChild<'s, T, C>,
    kind: T::Kind,
    location: u32,
}

impl<'s, T: NodeHead + DerivedNode + 's, C> ReservedKinded<'s, T, C> {
    /// Gives the node its child (the member `child_field` names) and links
    /// it as the record type its kind names.
    #[inline(always)]
    pub(super) fn complete(
        self,
        child_field: impl for<'h> FnOnce(&'h T) -> &'h Child<C>,
        child: Node<'s, C>,
    ) -> Node<'s, T> {
        let mut draft = self.reserved.complete(child_field, child);
        draft.set_head(self.kind, self.location);
        draft.publish_derived()
    }
}

/// The parser state for one use: `this.st().at(..)`, `this.st().next()`,
/// `this.st().scopes().lookup_ident(..)`, `this.st().angle_.set(..)`. It
/// borrows the handle, so it cannot be kept across a call that takes the
/// handle. Context guards also need to read state while the grammar
/// re-enters. Stream and scope operations each borrow only their own
/// member and release it before any further parser work.
pub(super) struct St<'r, 'a, E>(&'r ParserState<'a, E>);

impl<'a, E> std::ops::Deref for St<'_, 'a, E> {
    type Target = ParserState<'a, E>;
    #[inline(always)]
    fn deref(&self) -> &ParserState<'a, E> {
        self.0
    }
}

/// What a grammar file uses of the parser besides allocation and
/// speculation.
pub(super) trait StagedParser<'p, 'a, E> {
    /// The state, for one use.
    fn st(&mut self) -> St<'_, 'a, E>;
    /// The state's scalar cells for the whole borrow: the argument of a
    /// guard that restores one (`NestingGuard::new(this.cells())`). Nothing
    /// else is read through it.
    fn cells(&self) -> &'p ParserState<'a, E>;
}

impl<'p, 'a, E: ParserThrown> StagedParser<'p, 'a, E> for Ps<'p, '_, 'a, E> {
    #[inline(always)]
    fn st(&mut self) -> St<'_, 'a, E> {
        St(&self.host().state)
    }
    #[inline(always)]
    fn cells(&self) -> &'p ParserState<'a, E> {
        &self.host().state
    }
}

/// In the region tests keep a linked name separately from the ordinary
/// fields. The name is the only member tied to the region's brand.
#[cfg(test)]
struct SpecifierInfos<'a>(PhantomData<&'a ()>);
#[cfg(test)]
type LiftSpecifierInfo<'a> = (
    crate::compat::stage::LiftVal<SpecifierInfo<'a, Linked<'static>>>,
    Option<LiftRefNode<Name>>,
);

#[cfg(test)]
impl<'a> SpecifierInfos<'a> {
    fn join<'s>(
        (info, name): (
            SpecifierInfo<'a, Linked<'static>>,
            Option<RefNode<'s, Name>>,
        ),
    ) -> SpecifierInfo<'a, Linked<'s>> {
        let mut info = Self::narrow(info);
        info.type_name = name;
        info
    }
}

#[cfg(test)]
impl<'a> Carry for SpecifierInfos<'a> {
    type At<'x> = SpecifierInfo<'a, Linked<'x>>;
    // Member-wise: the record is invariant in the brand (a projection), so
    // the narrowing is spelled out; each member is the same value, the link
    // narrowed by subtyping.
    #[inline(always)]
    fn narrow<'o: 'i, 'i>(value: SpecifierInfo<'a, Linked<'o>>) -> SpecifierInfo<'a, Linked<'i>> {
        SpecifierInfo {
            has_type: value.has_type,
            c_auto_type: value.c_auto_type,
            c_auto_storage: value.c_auto_storage,
            has_typedef: value.has_typedef,
            has_friend: value.has_friend,
            defines_type: value.defines_type,
            type_scope: value.type_scope,
            type_template_member: value.type_template_member,
            type_name: value.type_name,
            type_name_info: value.type_name_info,
            type_mentions: value.type_mentions,
            only_int: value.only_int,
            sign_only: value.sign_only,
            complex_only: value.complex_only,
        }
    }
}

/// The template arguments of a qualified name's prefix (C++
/// `NameInfo::prefix_arguments` with `prefix_argument_count`), which the
/// staged name grammar keeps beside its `NameInfo` (contract 6.7: the raw
/// members stay inert in staged files): the arguments of the prefix's last
/// component, or the specialization record its binding names.
#[derive(Clone, Copy)]
pub(super) enum PrefixArguments<'s> {
    None,
    Component(ArenaSlice<'s, TemplateArgument>),
    /// A specialization record index plus one. Rewinding the region in
    /// which the record was created leaves an empty argument list.
    Record(std::num::NonZeroU8),
}

impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    #[inline(always)]
    pub(super) fn fixed_base_lookup_ident(
        this: &Ps<'_, '_, 'a, E>,
        cls: ScopeRef<'a>,
        identifier: &Identifier,
        prefix_only: bool,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        Self::fixed_base_lookup(this, cls, identifier, prefix_only, 0)
    }

    #[inline(always)]
    pub(super) fn prefix_parameter_base_lookup<'s>(
        this: &Ps<'_, 's, 'a, E>,
        templ: ScopeRef<'a>,
        arguments: &PrefixArguments<'s>,
        identifier: &Identifier,
        prefix_only: bool,
    ) -> Result<NameBinding<'a>, ParserFailure<E>> {
        let arguments = match *arguments {
            PrefixArguments::None => ArenaSlice::empty(),
            PrefixArguments::Component(arguments) => arguments,
            PrefixArguments::Record(record) => {
                Self::specialization_record_arguments(this, record.get())
            }
        };
        Self::parameter_base_lookup(this, templ, arguments, identifier, prefix_only, 0)
    }
}

impl<'a, E: ParserThrown, G> Staged<'a, E, G> {
    /// C++ `static_cast<EnumScope*>(scope)->definition` (parse_using's
    /// `using enum`): the definition an enum scope recorded, at the handle's
    /// brand; None for another scope, an enum scope without a definition, or
    /// one whose region was rewound. (Kernel requests, batch 3.)
    pub(super) fn enum_definition<'s>(
        this: &Ps<'_, 's, 'a, E>,
        scope: ScopeRef<'a>,
    ) -> Option<RefNode<'s, super::ast_declarations_h::EnumSpecifier>> {
        let index = super::name_scopes_h::Scope::enum_definition_index(scope)?;
        this.tables(|f| &f.5)
            .definition((index as usize).checked_sub(1)?)
    }

    /// C++ `scopes_.push_enum(name, definition)` (parse_enum_specifier,
    /// request S-8): an enum scope that records `definition`, the specifier
    /// being parsed, for [`Staged::enum_definition`]. The specifier is
    /// published before its enumerator-list is read; what the C++ writes
    /// into it afterwards (`enumerators`, `trailing_comma`, the end
    /// attributes) goes through its cells.
    pub(super) fn push_enum<'s>(
        this: &Ps<'_, 's, 'a, E>,
        name: Option<&'a Identifier>,
        definition: Option<RefNode<'s, super::ast_declarations_h::EnumSpecifier>>,
    ) -> Result<ScopeRef<'a>, BadAlloc> {
        let mut index = 0;
        if let Some(definition) = definition {
            index = (this.tables(|f| &f.5).push_definition(definition)? + 1) as u32;
        }
        this.cells().scopes().push_enum(name, index)
    }

    /// C++ `specialization_records_.at(record - 1)` (parse_base_clause): the
    /// argument list that [`Staged::specialization_record`] numbered
    /// `record`; a record that is not in the table stops the program (the
    /// C++ `at`). An entry of a rewound region is empty.
    pub(super) fn specialization_record_arguments<'s>(
        this: &Ps<'_, 's, 'a, E>,
        record: u8,
    ) -> ArenaSlice<'s, TemplateArgument> {
        this.tables(|f| &f.5)
            .record(usize::from(record).wrapping_sub(1))
    }
}

#[cfg(test)]
#[path = "parser_stage/k3_scope_attack_tests.rs"]
mod k3_scope_attack_tests;

#[cfg(test)]
#[path = "parser_stage/k_cell_attack_tests.rs"]
mod k_cell_attack_tests;

#[cfg(test)]
#[path = "parser_stage/k_chain_tests.rs"]
mod k_chain_tests;

#[cfg(test)]
#[path = "parser_stage/k_info_tests.rs"]
mod k_info_tests;

#[cfg(test)]
#[path = "parser_stage/k_access_tests.rs"]
mod k_access_tests;

#[cfg(test)]
#[path = "parser_stage/k_late_tests.rs"]
mod k_late_tests;

#[cfg(test)]
#[path = "parser_stage/k3_literal_tests.rs"]
mod k3_literal_tests;

#[cfg(test)]
#[path = "parser_stage/k3_selection_tests.rs"]
mod k3_selection_tests;

#[cfg(test)]
#[path = "parser_stage/k_late_paren_tests.rs"]
mod k_late_paren_tests;

#[cfg(test)]
#[path = "parser_stage/k_queue_tests.rs"]
mod k_queue_tests;

#[cfg(test)]
fn table_lens(p: &Ps<'_, '_, '_, ()>) -> (usize, usize, usize, bool) {
    let tables = p.tables(|f| &f.5);
    (
        tables.record_count(),
        tables.row_count(),
        tables.undo_count(),
        !tables.has_shared(),
    )
}

#[cfg(test)]
#[path = "parser_stage/k_root_tests.rs"]
mod k_root_tests;

#[cfg(test)]
#[path = "parser_stage/k_frame_tests.rs"]
mod k_frame_tests;

#[cfg(test)]
#[path = "parser_stage/k2_review_controls.rs"]
mod k2_review_controls;

#[cfg(test)]
#[path = "parser_stage/k3_review_controls.rs"]
mod k3_review_controls;

#[cfg(test)]
#[path = "parser_stage/k_shared_tests.rs"]
mod k_shared_tests;

#[cfg(test)]
#[path = "parser_stage/k_unit_tests.rs"]
mod k_unit_tests;

#[cfg(test)]
#[path = "parser_stage/k_lift_tests.rs"]
mod k_lift_tests;

#[cfg(test)]
#[path = "parser_stage/k_run_scope_tests.rs"]
mod k_run_scope_tests;

#[cfg(test)]
#[path = "parser_stage/k_parameter_base_tests.rs"]
mod k_parameter_base_tests;

#[cfg(test)]
#[path = "parser_stage/k_pending_tests.rs"]
mod k_pending_tests;

#[cfg(test)]
#[path = "parser_stage/k_enum_tests.rs"]
mod k_enum_tests;

#[cfg(test)]
#[path = "parser_stage/k_chain_tail_tests.rs"]
mod k_chain_tail_tests;

#[cfg(test)]
#[path = "parser_stage/s5_rounds_regress.rs"]
mod s5_rounds_regress;

type ScopeBrand<'s, Q> = PhantomData<(fn(&'s ()) -> &'s (), fn() -> Q)>;

type StageBrand<'a, E, G> = PhantomData<(&'a (), fn() -> (E, G))>;
