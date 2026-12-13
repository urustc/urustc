//! Translation of dev/src/sema/semantic_dump.cpp.
#![forbid(unsafe_code)]
use super::entity_records_h::EntityKind;
use super::fundamental_type_h::{FundamentalType, FundamentalTypeName};
use super::integral_arithmetic_cpp::is_signed_integral_type;
use super::semantic_graph_h::{BindingKind, ScopeKind};
use super::semantic_types_h::{RefQualifier, TypeKind, kConst, kRestrict, kVolatile};
use super::semantics_dump_cpp::{
    TypesDumpBinding, TypesDumpEnumerator, TypesDumpGraph, TypesDumpScope, TypesDumpType,
    WideEnumeratorParts,
};
use super::template_addresses_cpp::AddressParameterType;
use super::token_kind_h::TokenKind;
use crate::compat::node::Must as _;
use crate::compat::{
    byte_string::{ByteString, StringError},
    decimal,
    output_stream::OutputStream,
    vector,
};
#[inline(never)]
pub(super) fn AppendWideEnumeratorValue(
    value: WideEnumeratorParts,
    out: &mut ByteString,
) -> Result<(), StringError> {
    let mut magnitude = (u128::from(value.high) << 64) | u128::from(value.low);
    if value.signed && value.high >> 63 != 0 {
        crate::compat::cpp_try!(out.push_back(b'-'));
        magnitude = 0u128.wrapping_sub(magnitude);
    }
    let mut digits = [0u8; 40];
    let mut start = digits.len();
    loop {
        start -= 1;
        digits[start] = b'0' + (magnitude % 10) as u8;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    out.append(&digits[start..])
}

fn ClassKeySpelling(key: TokenKind) -> &'static [u8] {
    match key {
        TokenKind::KW_CLASS => b"class",
        TokenKind::KW_UNION => b"union",
        _ => b"struct",
    }
}

fn AppendCv(cv: u8, out: &mut ByteString) -> Result<(), StringError> {
    if cv & kConst != 0 {
        crate::compat::cpp_try!(out.append(b"const "));
    }
    if cv & kVolatile != 0 {
        crate::compat::cpp_try!(out.append(b"volatile "));
    }
    if cv & kRestrict != 0 {
        crate::compat::cpp_try!(out.append(b"restrict "));
    }
    Ok(())
}

fn AppendDeclaredType(
    declaration: TypesDumpBinding<'_>,
    out: &mut ByteString,
) -> Result<(), StringError> {
    if declaration.key() == TokenKind::KW_ENUM {
        crate::compat::cpp_try!(out.append(if declaration.scoped() {
            b"enum class "
        } else {
            b"enum "
        }));
    } else {
        crate::compat::cpp_try!(out.append(ClassKeySpelling(declaration.key())));
        crate::compat::cpp_try!(out.push_back(b' '));
    }
    out.append(declaration.name())
}

fn AppendEnumeratorValue(
    value: TypesDumpEnumerator,
    out: &mut ByteString,
) -> Result<(), StringError> {
    let (bits, signed) = match value {
        TypesDumpEnumerator::Wide(value) => return AppendWideEnumeratorValue(value, out),
        TypesDumpEnumerator::Short { bits, signed } => (bits, signed),
    };
    if signed && (bits as i64) < 0 {
        crate::compat::cpp_try!(out.push_back(b'-'));
        crate::compat::cpp_try!(out.append(
            crate::compat::cpp_try!(decimal::unsigned(0u64.wrapping_sub(bits),)).as_bytes(),
        ));
    } else {
        crate::compat::cpp_try!(
            out.append(crate::compat::cpp_try!(decimal::unsigned(bits)).as_bytes(),)
        );
    }
    Ok(())
}

// Reverse physical fields preserve C++ reverse member destruction after Drop's
// unconditional final write. The stream remains the caller's persistent owner.
struct DumpWriter<'a> {
    line_: ByteString,
    out_: &'a mut dyn OutputStream,
}
impl<'a> DumpWriter<'a> {
    fn new(out: &'a mut dyn OutputStream) -> Self {
        Self {
            out_: out,
            line_: ByteString::new(),
        }
    }
}
impl Drop for DumpWriter<'_> {
    fn drop(&mut self) {
        self.flush();
    }
}
impl DumpWriter<'_> {
    fn indent(&mut self, depth: u32) -> Result<(), StringError> {
        self.line_
            .resize(self.line_.len() + depth.wrapping_mul(2) as usize, b' ')
    }
    fn end_line(&mut self) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.line_.push_back(b'\n'));
        if self.line_.len() > (1u32 << 16) as usize {
            self.flush();
        }
        Ok(())
    }
    fn flush(&mut self) {
        self.out_.write(self.line_.as_bytes());
        self.line_.erase_suffix(0);
    }
    fn header(&mut self, scope: TypesDumpScope<'_>, depth: u32) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.indent(depth));
        match scope.kind() {
            ScopeKind::Namespace => {
                crate::compat::cpp_try!(self.line_.append(b"scope namespace "))
            }
            ScopeKind::TemplateParameters => {
                crate::compat::cpp_try!(self.line_.append(b"scope template-parameters"))
            }
            ScopeKind::Class => {
                crate::compat::cpp_try!(self.line_.append(b"scope class "))
            }
            ScopeKind::Enum => {
                crate::compat::cpp_try!(self.line_.append(b"scope enum "))
            }
            ScopeKind::Function => {
                crate::compat::cpp_try!(self.line_.append(b"scope function "))
            }
            ScopeKind::Block => {
                crate::compat::cpp_try!(self.line_.append(b"scope block"))
            }
            _ => {}
        }
        if let Some(label) = scope.label() {
            crate::compat::cpp_try!(self.line_.append(label));
        }
        self.end_line()
    }
    fn binding(&mut self, binding: TypesDumpBinding<'_>, depth: u32) -> Result<(), StringError> {
        crate::compat::cpp_try!(self.indent(depth));
        match binding.kind() {
            BindingKind::Type => {
                crate::compat::cpp_try!(self.line_.append(b"type "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                if binding.entity().must().kind() == EntityKind::Class
                    || binding.entity().must().kind() == EntityKind::Enum
                {
                    crate::compat::cpp_try!(AppendDeclaredType(binding, &mut self.line_,));
                } else {
                    crate::compat::cpp_try!(AppendTypeSpelling(
                        binding.entity().must().ty().must(),
                        &mut self.line_,
                    ));
                }
            }
            BindingKind::TypeAlias => {
                crate::compat::cpp_try!(self.line_.append(b"type-alias "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendTypeSpelling(binding.ty().must(), &mut self.line_,));
            }
            BindingKind::Concept => {
                crate::compat::cpp_try!(self.line_.append(b"concept "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
            }
            BindingKind::Enumerator => {
                crate::compat::cpp_try!(self.line_.append(b"enumerator "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendDeclaredType(
                    binding.declaration().must(),
                    &mut self.line_,
                ));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendEnumeratorValue(
                    binding.entity().must().enumerator(),
                    &mut self.line_,
                ));
            }
            BindingKind::Function => {
                crate::compat::cpp_try!(self.line_.append(b"function "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendTypeSpelling(binding.ty().must(), &mut self.line_,));
            }
            BindingKind::Variable => {
                crate::compat::cpp_try!(self.line_.append(b"variable "));
                crate::compat::cpp_try!(self.line_.append(binding.name()));
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendTypeSpelling(
                    binding.entity().must().ty().must(),
                    &mut self.line_,
                ));
            }
            BindingKind::Parameter => {
                crate::compat::cpp_try!(self.line_.append(b"parameter "));
                if let Some(name) = binding.identifier() {
                    crate::compat::cpp_try!(self.line_.append(name,));
                }
                crate::compat::cpp_try!(self.line_.push_back(b' '));
                crate::compat::cpp_try!(AppendTypeSpelling(binding.ty().must(), &mut self.line_,));
            }
            _ => {}
        }
        self.end_line()
    }
    fn scope(&mut self, root: TypesDumpScope<'_>, depth: u32) -> Result<(), StringError> {
        let mut stack = Vec::new();
        crate::compat::cpp_try!(vector::push(&mut stack, (root, depth)));
        let mut children = Vec::new();
        while !stack.is_empty() {
            let scope = stack.last().unwrap().0;
            let level = stack.last().unwrap().1;
            stack.pop();
            crate::compat::cpp_try!(self.header(scope, level));
            let mut binding = scope.bindings();
            while let Some(current) = binding {
                if !current.hidden() {
                    crate::compat::cpp_try!(self.binding(current, level.wrapping_add(1)));
                }
                binding = current.next();
            }
            children.clear();
            let mut child = scope.children();
            while let Some(current) = child {
                if current.dumped() {
                    crate::compat::cpp_try!(vector::push(&mut children, current));
                }
                child = current.next_sibling();
            }
            for i in (0..children.len()).rev() {
                crate::compat::cpp_try!(vector::push(
                    &mut stack,
                    (children[i], level.wrapping_add(1)),
                ));
            }
        }
        Ok(())
    }
}

fn AppendTypeSpelling(
    mut r#type: TypesDumpType<'_>,
    out: &mut ByteString,
) -> Result<(), StringError> {
    loop {
        let type_ref = r#type.data();
        if type_ref.kind != TypeKind::Array
            && type_ref.kind != TypeKind::Function
            && !(type_ref.kind == TypeKind::LValueReference
                || type_ref.kind == TypeKind::RValueReference)
        {
            crate::compat::cpp_try!(AppendCv(type_ref.cv, out));
        }
        match type_ref.kind {
            TypeKind::Fundamental => {
                crate::compat::cpp_try!(
                    out.append(FundamentalTypeName(type_ref.fundamental).to_bytes())
                );
                return Ok(());
            }
            TypeKind::BitInt => {
                let r#type = type_ref;
                if r#type.fundamental == FundamentalType::UnsignedInt {
                    crate::compat::cpp_try!(out.append(b"unsigned "));
                }
                let width = crate::compat::cpp_try!(decimal::unsigned(r#type.bound));
                let mut spelling = crate::compat::cpp_try!(ByteString::from_bytes(b"_BitInt("));
                crate::compat::cpp_try!(spelling.append(width.as_bytes()));
                crate::compat::cpp_try!(spelling.push_back(b')'));
                return out.append(spelling.as_bytes());
            }
            TypeKind::Class => {
                crate::compat::cpp_try!(
                    out.append(ClassKeySpelling(r#type.entity().must().class_key(),))
                );
                crate::compat::cpp_try!(out.push_back(b' '));
                crate::compat::cpp_try!(out.append(r#type.entity().must().label()));
                return Ok(());
            }
            TypeKind::Enum => {
                crate::compat::cpp_try!(out.append(if r#type.entity().must().scoped() {
                    b"enum class "
                } else {
                    b"enum "
                },));
                crate::compat::cpp_try!(out.append(r#type.entity().must().label()));
                return Ok(());
            }
            TypeKind::TemplateParameter => {
                crate::compat::cpp_try!(out.append(b"typename "));
                crate::compat::cpp_try!(out.append(r#type.entity().must().label()));
                return Ok(());
            }
            TypeKind::Template => {
                crate::compat::cpp_try!(out.append(b"template "));
                crate::compat::cpp_try!(
                    out.append(r#type.entity().must().identifier().unwrap_or(b""))
                );
                return Ok(());
            }
            TypeKind::Value => {
                if AddressParameterType(r#type.element().data()) {
                    crate::compat::cpp_try!(out.append(if type_ref.entity.is_null() {
                        b"nullptr"
                    } else if type_ref.element_type().must().kind == TypeKind::LValueReference
                        || type_ref.element_type().must().kind == TypeKind::RValueReference
                    {
                        b""
                    } else {
                        b"&"
                    },));
                    crate::compat::cpp_try!(
                        out.append(
                            r#type
                                .entity()
                                .and_then(|entity| entity.identifier())
                                .unwrap_or(b"")
                        )
                    );
                    return Ok(());
                }
                let value = if is_signed_integral_type(r#type.element().data()) {
                    crate::compat::cpp_try!(decimal::signed(type_ref.bound as i64))
                } else {
                    crate::compat::cpp_try!(decimal::unsigned(type_ref.bound))
                };
                crate::compat::cpp_try!(out.append(value.as_bytes()));
                return Ok(());
            }
            TypeKind::Pack => {
                crate::compat::cpp_try!(out.append(b"pack of ("));
                let view = r#type;
                let r#type = type_ref;
                for i in 0..r#type.param_count() {
                    if i != 0 {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    crate::compat::cpp_try!(AppendTypeSpelling(view.parameter(i as usize), out,));
                }
                crate::compat::cpp_try!(out.push_back(b')'));
                return Ok(());
            }
            TypeKind::Expansion => {
                crate::compat::cpp_try!(out.append(b"expansion of "))
            }
            TypeKind::BoundPack => crate::compat::cpp_try!(out.append(b"bound ")),
            TypeKind::TemplateTemplateParameter => {
                crate::compat::cpp_try!(out.append(b"template-parameter "));
                crate::compat::cpp_try!(out.append(r#type.entity().must().label()));
                return Ok(());
            }
            TypeKind::Pointer => crate::compat::cpp_try!(out.append(b"pointer to ")),
            TypeKind::LValueReference => {
                crate::compat::cpp_try!(out.append(b"lvalue-reference to "))
            }
            TypeKind::RValueReference => {
                crate::compat::cpp_try!(out.append(b"rvalue-reference to "))
            }
            TypeKind::MemberPointer => {
                crate::compat::cpp_try!(out.append(b"member-pointer of "));
                crate::compat::cpp_try!(AppendTypeSpelling(r#type.owner(), out));
                crate::compat::cpp_try!(out.append(b" to "));
            }
            TypeKind::Complex => crate::compat::cpp_try!(out.append(b"complex ")),
            TypeKind::BlockPointer => {
                crate::compat::cpp_try!(out.append(b"block-pointer to "))
            }
            TypeKind::Mode => {
                crate::compat::cpp_try!(out.append(if type_ref.bound != 0 {
                    b"complex mode of "
                } else {
                    b"mode of "
                }))
            }
            TypeKind::Vector => {
                crate::compat::cpp_try!(out.append(b"vector of "));
                crate::compat::cpp_try!(
                    out.append(
                        crate::compat::cpp_try!(decimal::unsigned(type_ref.bound)).as_bytes(),
                    )
                );
                crate::compat::cpp_try!(out.push_back(b' '));
            }
            TypeKind::Array => {
                crate::compat::cpp_try!(out.append(b"array of "));
                crate::compat::cpp_try!(
                    out.append(
                        crate::compat::cpp_try!(decimal::unsigned(type_ref.bound)).as_bytes(),
                    )
                );
                crate::compat::cpp_try!(out.push_back(b' '));
            }
            TypeKind::Function => {
                crate::compat::cpp_try!(out.append(b"function of ("));
                let view = r#type;
                let r#type = type_ref;
                for i in 0..r#type.param_count() {
                    if i != 0 {
                        crate::compat::cpp_try!(out.append(b", "));
                    }
                    crate::compat::cpp_try!(AppendTypeSpelling(view.parameter(i as usize), out,));
                }
                if r#type.variadic {
                    crate::compat::cpp_try!(out.append(if r#type.param_count() != 0 {
                        b", ..."
                    } else {
                        b"..."
                    },));
                }
                crate::compat::cpp_try!(out.push_back(b')'));
                if r#type.function_cv & kConst != 0 {
                    crate::compat::cpp_try!(out.append(b" const"));
                }
                if r#type.function_cv & kVolatile != 0 {
                    crate::compat::cpp_try!(out.append(b" volatile"));
                }
                if r#type.r#ref != RefQualifier::None {
                    crate::compat::cpp_try!(out.append(if r#type.r#ref == RefQualifier::LValue {
                        b" &"
                    } else {
                        b" &&"
                    },));
                }
                crate::compat::cpp_try!(out.append(b" returning "));
            }
            _ => {}
        }
        r#type = r#type.element();
    }
}

#[inline(never)]
pub fn PrintTypesDump<'a>(
    graph: &'a super::semantic_unit_h::SemanticGraph<'a>,
    out: &mut dyn OutputStream,
) -> Result<(), StringError> {
    let graph = TypesDumpGraph::admit(graph);
    let mut writer = DumpWriter::new(out);
    writer.out_.insert_bytes(b"translation-unit\n");
    writer.scope(graph.global(), 1)
}
