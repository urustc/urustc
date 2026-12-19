//! Itanium ABI name mangling (section 5.1).
use super::abi_encoder_h::{AbiEncoder, AbiTarget, EncoderError, Encoding};
use super::abi_encoding_error_h::EncodingError;
use super::abi_graph_h::*;
use super::abi_mangle_h::*;
use super::abi_stats_h::AbiMangleStats;
use super::stack_budget_h::{stack_budget_bytes, stack_bytes_used};
use crate::compat::byte_string::ByteString;
use crate::compat::vector;
use std::ffi::CStr;
use std::ptr;

fn fail(message: &CStr) -> Result<(), EncoderError> {
    Err(EncoderError::Encoding(crate::compat::cpp_try!(
        EncodingError::from_cstr(message)
    )))
}

impl AbiEncoder {
    pub fn new(graph: *const AbiGraph, stats: *mut AbiMangleStats) -> Self {
        Self::unbound(graph, stats, stack_budget_bytes())
    }
}

impl Encoding<'_> {
    fn put_number(&mut self, mut value: u64) -> Result<(), EncoderError> {
        let mut digits = [0u8; 24];
        let mut count = 0;
        loop {
            digits[count] = (b'0' as u64 + value % 10) as u8;
            count += 1;
            value /= 10;
            if value == 0 {
                break;
            }
        }
        while count > 0 {
            count -= 1;
            crate::compat::cpp_try!(self.out().push_back(digits[count]));
        }
        Ok(())
    }
    fn put_signed(&mut self, value: i64) -> Result<(), EncoderError> {
        if value < 0 {
            crate::compat::cpp_try!(self.put_byte(b'n'));
            crate::compat::cpp_try!(self.put_number(0u64.wrapping_sub(value as u64)));
        } else {
            crate::compat::cpp_try!(self.put_number(value as u64));
        }
        Ok(())
    }
    fn put_source_name(&mut self, string: AbiNode) -> Result<(), EncoderError> {
        let text = self.graph().text(string);
        crate::compat::cpp_try!(self.put_number(text.len() as u64));
        crate::compat::cpp_try!(self.out().append(text));
        Ok(())
    }
    fn put_tags(&mut self, tagged: &AbiNodeData) -> Result<(), EncoderError> {
        let graph = self.graph();
        if tagged.kind == ABI_NODE_NAME && (tagged.flags & ABI_FLAG_HIDDEN_TAGS) != 0 {
            return Ok(());
        }
        let tags = graph.list_of(tagged);
        for &tag in tags {
            crate::compat::cpp_try!(self.put_byte(b'B'));
            crate::compat::cpp_try!(self.put_source_name(tag));
        }
        Ok(())
    }
    fn put_discriminator(&mut self, discriminator_plus_one: u32) -> Result<(), EncoderError> {
        if discriminator_plus_one == 0 {
            return Ok(());
        }
        let number = discriminator_plus_one - 1;
        crate::compat::cpp_try!(self.put_byte(b'_'));
        if number < 10 {
            crate::compat::cpp_try!(self.put_number(number as u64));
        } else {
            crate::compat::cpp_try!(self.put_byte(b'_'));
            crate::compat::cpp_try!(self.put_number(number as u64));
            crate::compat::cpp_try!(self.put_byte(b'_'));
        }
        Ok(())
    }
    fn lookup(&self, node: AbiNode, index: &mut u32) -> bool {
        if node as usize >= self.slots_ref().len() || self.slots_ref()[node as usize] == 0 {
            return false;
        }
        let candidate = self.slots_ref()[node as usize] - 1;
        if candidate as usize >= self.entries_ref().len()
            || self.entries_ref()[candidate as usize] != node
        {
            return false;
        }
        *index = candidate;
        true
    }
    fn substitute(&mut self, node: AbiNode) -> Result<bool, EncoderError> {
        if let Some(stats) = self.stats() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.substitution_lookups = stats.substitution_lookups.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.substitution_lookups.pre_increment();
            }
        }
        let mut index = 0;
        if !self.lookup(node, &mut index) {
            return Ok(false);
        }
        if let Some(stats) = self.stats() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.substitution_hits = stats.substitution_hits.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.substitution_hits.pre_increment();
            }
        }
        crate::compat::cpp_try!(self.put_byte(b'S'));
        if index != 0 {
            let mut number = index - 1;
            let mut digits = [0u8; 8];
            let mut count = 0;
            loop {
                let digit = number % 36;
                digits[count] = if digit < 10 {
                    b'0' as u32 + digit
                } else {
                    b'A' as u32 + digit - 10
                } as u8;
                count += 1;
                number /= 36;
                if number == 0 {
                    break;
                }
            }
            while count > 0 {
                count -= 1;
                crate::compat::cpp_try!(self.put_byte(digits[count]));
            }
        }
        crate::compat::cpp_try!(self.put_byte(b'_'));
        Ok(true)
    }
    fn record(&mut self, node: AbiNode) -> Result<(), EncoderError> {
        let mut existing = 0;
        if self.lookup(node, &mut existing) {
            return Ok(());
        }
        if node as usize >= self.slots().len() {
            let size = self.graph().size() as usize;
            crate::compat::cpp_try!(vector::resize(self.slots(), size, 0));
        }
        crate::compat::cpp_try!(vector::push(self.entries(), node));
        self.slots()[node as usize] = self.entries().len() as u32;
        if let Some(stats) = self.stats() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.substitution_entries = stats.substitution_entries.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.substitution_entries.pre_increment();
            }
        }
        Ok(())
    }
    fn check_no_qualifiers(&self, qualifiers: u32) -> Result<(), EncoderError> {
        if qualifiers != 0 {
            crate::compat::cpp_try!(fail(c"function qualifiers need a member function name",));
        }
        Ok(())
    }
    fn check_stack(&self) -> Result<(), EncoderError> {
        let marker = 0u8;
        if stack_bytes_used(self.stack_base(), ptr::addr_of!(marker) as usize) > self.stack_budget()
        {
            crate::compat::cpp_try!(fail(c"ABI name nested too deeply"));
        }
        Ok(())
    }
    fn encode_type(&mut self, mut ty: AbiNode) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.check_stack());
        let chain_base = self.chain().len();
        let graph = self.graph();
        loop {
            let data = graph.node(ty);
            if data.kind == ABI_NODE_BUILTIN
                && !abi_builtin_type_is_substitutable(AbiBuiltinTypeKind(data.code as u8))
            {
                crate::compat::cpp_try!(
                    self.put_text(abi_builtin_type_code(AbiBuiltinTypeKind(data.code as u8)))
                );
                break;
            }
            if data.kind == ABI_NODE_STD_ABBREVIATION && data.list_size == 0 {
                crate::compat::cpp_try!(self.encode_abbreviation(data));
                break;
            }
            if crate::compat::cpp_try!(self.substitute(ty)) {
                break;
            }
            let mut next = data.a;
            match data.kind {
                ABI_NODE_POINTER => crate::compat::cpp_try!(self.put_byte(b'P')),
                ABI_NODE_LVALUE_REFERENCE => crate::compat::cpp_try!(self.put_byte(b'R')),
                ABI_NODE_RVALUE_REFERENCE => crate::compat::cpp_try!(self.put_byte(b'O')),
                ABI_NODE_PACK_EXPANSION => crate::compat::cpp_try!(self.put_text(c"Dp")),
                ABI_NODE_COMPLEX => crate::compat::cpp_try!(self.put_byte(b'C')),
                ABI_NODE_QUALIFIED => {
                    crate::compat::cpp_try!(self.encode_qualifiers(data.code as u32))
                }
                ABI_NODE_VENDOR_QUALIFIED => {
                    crate::compat::cpp_try!(self.put_byte(b'U'));
                    crate::compat::cpp_try!(self.put_source_name(data.b));
                }
                ABI_NODE_ARRAY => {
                    crate::compat::cpp_try!(self.put_text(
                        if data.flags == ABI_ARRAY_BOUND_VECTOR.0 {
                            c"Dv"
                        } else {
                            c"A"
                        },
                    ));
                    if data.flags == ABI_ARRAY_BOUND_VALUE.0
                        || data.flags == ABI_ARRAY_BOUND_VECTOR.0
                    {
                        crate::compat::cpp_try!(
                            self.put_number(((data.c as u64) << 32) | data.b as u64)
                        );
                    } else if data.flags == ABI_ARRAY_BOUND_EXPRESSION.0 {
                        crate::compat::cpp_try!(self.encode_expression(data.b));
                    }
                    crate::compat::cpp_try!(self.put_byte(b'_'));
                }
                ABI_NODE_MEMBER_POINTER => {
                    crate::compat::cpp_try!(self.put_byte(b'M'));
                    crate::compat::cpp_try!(self.encode_type(data.a));
                    next = data.b;
                }
                _ => next = ABI_NONE,
            }
            if next == ABI_NONE {
                crate::compat::cpp_try!(self.encode_type_node(ty, data));
                break;
            }
            crate::compat::cpp_try!(vector::push(self.chain(), ty));
            ty = next;
        }
        while self.chain().len() > chain_base {
            let link = *self.chain().last().unwrap();
            crate::compat::cpp_try!(self.record(link));
            self.chain().pop();
        }
        Ok(())
    }
    fn encode_type_node(&mut self, ty: AbiNode, data: &AbiNodeData) -> Result<(), EncoderError> {
        match data.kind {
            ABI_NODE_BUILTIN => crate::compat::cpp_try!(
                self.put_text(abi_builtin_type_code(AbiBuiltinTypeKind(data.code as u8)))
            ),
            ABI_NODE_FUNCTION_TYPE => {
                crate::compat::cpp_try!(self.encode_function_type(data))
            }
            ABI_NODE_TEMPLATE_PARAM => {
                crate::compat::cpp_try!(self.encode_prefix(ty));
                return Ok(());
            }
            ABI_NODE_DECLTYPE => {
                crate::compat::cpp_try!(self.put_text(
                    if (data.flags & ABI_FLAG_ID_EXPRESSION) != 0 {
                        c"Dt"
                    } else {
                        c"DT"
                    },
                ));
                crate::compat::cpp_try!(self.encode_expression(data.a));
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_VENDOR_TYPE => {
                crate::compat::cpp_try!(self.put_byte(b'u'));
                crate::compat::cpp_try!(self.put_source_name(data.a));
                if data.list_size != 0 {
                    crate::compat::cpp_try!(self.encode_template_args(data));
                }
            }
            ABI_NODE_NAME | ABI_NODE_TEMPLATE_ID => {
                crate::compat::cpp_try!(self.encode_name(ty, 0))
            }
            ABI_NODE_STD_ABBREVIATION => {
                crate::compat::cpp_try!(self.encode_abbreviation(data))
            }
            _ => crate::compat::cpp_try!(fail(c"ABI node is not a type")),
        }
        crate::compat::cpp_try!(self.record(ty));
        Ok(())
    }
    fn encode_qualifiers(&mut self, qualifiers: u32) -> Result<(), EncoderError> {
        if (qualifiers & ABI_QUALIFIER_RESTRICT.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'r'));
        }
        if (qualifiers & ABI_QUALIFIER_VOLATILE.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'V'));
        }
        if (qualifiers & ABI_QUALIFIER_CONST.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'K'));
        }
        Ok(())
    }
    fn encode_function_type(&mut self, data: &AbiNodeData) -> Result<(), EncoderError> {
        let graph = self.graph();
        crate::compat::cpp_try!(self.encode_qualifiers(data.code as u32));
        if data.c != ABI_NONE {
            crate::compat::cpp_try!(self.put_text(c"DO"));
            crate::compat::cpp_try!(self.encode_expression(data.c));
            crate::compat::cpp_try!(self.put_byte(b'E'));
        } else if (data.flags & ABI_FLAG_NONTHROWING) != 0 {
            crate::compat::cpp_try!(self.put_text(c"Do"));
        }
        crate::compat::cpp_try!(self.put_byte(b'F'));
        if data.a != ABI_NONE {
            crate::compat::cpp_try!(self.encode_type(data.a));
        }
        for &item in graph.list_of(data) {
            crate::compat::cpp_try!(self.encode_type(item));
        }
        if data.list_size == 0 && (data.flags & ABI_FLAG_VARIADIC) == 0 {
            crate::compat::cpp_try!(self.put_byte(b'v'));
        }
        if (data.flags & ABI_FLAG_VARIADIC) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'z'));
        }
        if (data.code as u32 & ABI_QUALIFIER_LVALUE_REF.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'R'));
        } else if (data.code as u32 & ABI_QUALIFIER_RVALUE_REF.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'O'));
        }
        crate::compat::cpp_try!(self.put_byte(b'E'));
        Ok(())
    }
}

impl Encoding<'_> {
    fn encode_name(&mut self, name: AbiNode, qualifiers: u32) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(name);
        if data.kind == ABI_NODE_STD_ABBREVIATION {
            crate::compat::cpp_try!(self.encode_abbreviation(data));
            return Ok(());
        }
        let is_template = data.kind == ABI_NODE_TEMPLATE_ID;
        let final_name = if is_template { data.a } else { name };
        let final_data = graph.node(final_name);
        let final_kind = final_data.kind;
        if final_kind != ABI_NODE_NAME {
            if !is_template {
                crate::compat::cpp_try!(fail(c"ABI name has no final name component"));
            }
            crate::compat::cpp_try!(self.encode_prefix(final_name));
            crate::compat::cpp_try!(self.encode_template_args(data));
            return Ok(());
        }
        let parent = final_data.a;
        let parent_kind = graph.kind(parent);
        if parent == ABI_NONE || parent_kind == ABI_NODE_STD {
            crate::compat::cpp_try!(self.check_no_qualifiers(qualifiers));
            if is_template {
                crate::compat::cpp_try!(self.encode_prefix(final_name));
                crate::compat::cpp_try!(self.encode_template_args(data));
                return Ok(());
            }
            if parent_kind == ABI_NODE_STD {
                crate::compat::cpp_try!(self.put_text(c"St"));
            }
            crate::compat::cpp_try!(self.encode_unqualified(final_data));
            return Ok(());
        }
        if parent_kind == ABI_NODE_FUNCTION_SCOPE {
            crate::compat::cpp_try!(self.encode_local_name(name, data, final_name, qualifiers));
            return Ok(());
        }
        let mut root = parent;
        let mut local = final_name;
        while graph.kind(root) == ABI_NODE_NAME || graph.kind(root) == ABI_NODE_TEMPLATE_ID {
            let component = if graph.kind(root) == ABI_NODE_TEMPLATE_ID {
                graph.node(root).a
            } else {
                root
            };
            if graph.kind(component) != ABI_NODE_NAME {
                break;
            }
            local = component;
            root = graph.node(component).a;
        }
        if graph.kind(root) == ABI_NODE_FUNCTION_SCOPE && !self.chain_has_known_prefix(data) {
            crate::compat::cpp_try!(self.encode_local_name(name, data, local, qualifiers));
            return Ok(());
        }
        crate::compat::cpp_try!(self.encode_nested_name(data, qualifiers));
        Ok(())
    }
    fn encode_nested_name(
        &mut self,
        data: &AbiNodeData,
        qualifiers: u32,
    ) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.put_byte(b'N'));
        if qualifiers & ABI_QUALIFIER_EXPLICIT_OBJECT.0 as u32 != 0 {
            self.put_byte(b'H')?;
        }
        crate::compat::cpp_try!(self.encode_qualifiers(qualifiers));
        if (qualifiers & ABI_QUALIFIER_LVALUE_REF.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'R'));
        } else if (qualifiers & ABI_QUALIFIER_RVALUE_REF.0 as u32) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'O'));
        }
        crate::compat::cpp_try!(self.encode_prefix(data.a));
        if data.kind == ABI_NODE_TEMPLATE_ID {
            crate::compat::cpp_try!(self.encode_template_args(data));
        } else {
            crate::compat::cpp_try!(self.encode_unqualified(data));
        }
        crate::compat::cpp_try!(self.put_byte(b'E'));
        Ok(())
    }
    fn encode_local_name(
        &mut self,
        name: AbiNode,
        data: &AbiNodeData,
        local: AbiNode,
        qualifiers: u32,
    ) -> Result<(), EncoderError> {
        let graph = self.graph();
        let local_data = graph.node(local);
        crate::compat::cpp_try!(self.encode_context(local_data.a));
        let is_template = data.kind == ABI_NODE_TEMPLATE_ID;
        let final_name = if is_template { data.a } else { name };
        if final_name == local {
            crate::compat::cpp_try!(self.check_no_qualifiers(qualifiers));
            if is_template {
                crate::compat::cpp_try!(self.encode_prefix(final_name));
                crate::compat::cpp_try!(self.encode_template_args(data));
            } else {
                crate::compat::cpp_try!(self.encode_unqualified(local_data));
            }
        } else {
            crate::compat::cpp_try!(self.encode_nested_name(data, qualifiers));
        }
        crate::compat::cpp_try!(self.put_discriminator(local_data.c));
        Ok(())
    }
    fn chain_has_known_prefix(&self, name: &AbiNodeData) -> bool {
        let graph = self.graph();
        let mut prefix = name.a;
        while prefix != ABI_NONE {
            let kind = graph.kind(prefix);
            if kind != ABI_NODE_NAME && kind != ABI_NODE_TEMPLATE_ID {
                return false;
            }
            let mut index = 0;
            if self.lookup(prefix, &mut index) {
                return true;
            }
            prefix = graph.node(prefix).a;
        }
        false
    }
    fn encode_prefix(&mut self, scope: AbiNode) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.check_stack());
        let chain_base = self.chain().len();
        let mut node = scope;
        let graph = self.graph();
        loop {
            let data = graph.node(node);
            let kind = data.kind;
            let mut index = 0;
            if (kind != ABI_NODE_NAME && kind != ABI_NODE_TEMPLATE_ID)
                || self.lookup(node, &mut index)
            {
                break;
            }
            crate::compat::cpp_try!(vector::push(self.chain(), node));
            node = data.a;
            if kind == ABI_NODE_NAME
                && (node == ABI_NONE || graph.kind(node) == ABI_NODE_FUNCTION_SCOPE)
            {
                node = ABI_NONE;
                break;
            }
        }
        if node != ABI_NONE {
            crate::compat::cpp_try!(self.encode_prefix_root(node));
        }
        while self.chain().len() > chain_base {
            let link = *self.chain().last().unwrap();
            self.chain().pop();
            let link_data = graph.node(link);
            if link_data.kind == ABI_NODE_NAME {
                crate::compat::cpp_try!(self.encode_unqualified(link_data));
            } else {
                crate::compat::cpp_try!(self.encode_template_args(link_data));
            }
            crate::compat::cpp_try!(self.record(link));
        }
        Ok(())
    }
    fn encode_prefix_root(&mut self, scope: AbiNode) -> Result<(), EncoderError> {
        let data = self.graph().node(scope);
        match data.kind {
            ABI_NODE_NAME | ABI_NODE_TEMPLATE_ID => {
                crate::compat::cpp_try!(self.substitute(scope));
            }
            ABI_NODE_STD => crate::compat::cpp_try!(self.put_text(c"St")),
            ABI_NODE_STD_ABBREVIATION => {
                if data.list_size == 0 {
                    crate::compat::cpp_try!(self.encode_abbreviation(data));
                } else if !crate::compat::cpp_try!(self.substitute(scope)) {
                    crate::compat::cpp_try!(self.encode_abbreviation(data));
                    crate::compat::cpp_try!(self.record(scope));
                }
            }
            ABI_NODE_TEMPLATE_PARAM => {
                if crate::compat::cpp_try!(self.substitute(scope)) {
                    return Ok(());
                }
                crate::compat::cpp_try!(self.encode_template_param(data));
                if (data.flags & ABI_FLAG_SUBSTITUTABLE) != 0 {
                    crate::compat::cpp_try!(self.record(scope));
                }
            }
            ABI_NODE_DECLTYPE | ABI_NODE_VENDOR_TYPE => {
                crate::compat::cpp_try!(self.encode_type(scope))
            }
            _ => crate::compat::cpp_try!(fail(c"invalid ABI name prefix")),
        }
        Ok(())
    }
    fn encode_unqualified(&mut self, data: &AbiNodeData) -> Result<(), EncoderError> {
        let graph = self.graph();
        if (data.flags & ABI_FLAG_INTERNAL) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'L'));
        }
        let unqualified = graph.node(data.b);
        match unqualified.kind {
            ABI_NODE_STRING => crate::compat::cpp_try!(self.put_source_name(data.b)),
            ABI_NODE_OPERATOR_NAME => crate::compat::cpp_try!(
                self.put_text(abi_terminal_code(AbiTerminalKind(unqualified.code as u8)))
            ),
            ABI_NODE_CTOR_DTOR_NAME => {
                if unqualified.a != ABI_NONE {
                    crate::compat::cpp_try!(self.put_text(
                        if unqualified.code == ABI_TERMINAL_CONSTRUCTOR_BASE.0 as u16 {
                            c"CI2"
                        } else {
                            c"CI1"
                        },
                    ));
                    if graph.kind(unqualified.a) == ABI_NODE_NAME
                        || graph.kind(unqualified.a) == ABI_NODE_TEMPLATE_ID
                    {
                        crate::compat::cpp_try!(self.encode_name(unqualified.a, 0));
                    } else {
                        crate::compat::cpp_try!(self.encode_type(unqualified.a));
                    }
                } else {
                    crate::compat::cpp_try!(
                        self.put_text(abi_terminal_code(AbiTerminalKind(unqualified.code as u8)))
                    );
                }
            }
            ABI_NODE_CONVERSION_NAME => {
                crate::compat::cpp_try!(self.put_text(c"cv"));
                crate::compat::cpp_try!(self.encode_type(unqualified.a));
            }
            ABI_NODE_LITERAL_OPERATOR_NAME => {
                crate::compat::cpp_try!(self.put_text(c"li"));
                crate::compat::cpp_try!(self.put_source_name(unqualified.a));
            }
            ABI_NODE_CLOSURE_NAME => {
                crate::compat::cpp_try!(self.put_text(c"Ul"));
                for &declaration in &graph.list_of(unqualified)[..unqualified.c as usize] {
                    crate::compat::cpp_try!(self.encode_template_param_decl(declaration));
                }
                for &item in &graph.list_of(unqualified)[unqualified.c as usize..] {
                    crate::compat::cpp_try!(self.encode_type(item));
                }
                if (unqualified.flags & ABI_FLAG_VARIADIC) != 0 {
                    crate::compat::cpp_try!(self.put_byte(b'z'));
                } else if unqualified.list_size == unqualified.c {
                    crate::compat::cpp_try!(self.put_byte(b'v'));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
                if unqualified.a != 0 {
                    crate::compat::cpp_try!(self.put_number((unqualified.a - 1) as u64));
                }
                crate::compat::cpp_try!(self.put_byte(b'_'));
            }
            ABI_NODE_UNNAMED_TYPE_NAME => {
                crate::compat::cpp_try!(self.put_text(c"Ut"));
                if unqualified.a != 0 {
                    crate::compat::cpp_try!(self.put_number((unqualified.a - 1) as u64));
                }
                crate::compat::cpp_try!(self.put_byte(b'_'));
            }
            ABI_NODE_DECOMPOSITION_NAME => {
                crate::compat::cpp_try!(self.put_text(c"DC"));
                for &item in graph.list_of(unqualified) {
                    crate::compat::cpp_try!(self.put_source_name(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            _ => crate::compat::cpp_try!(fail(c"invalid ABI unqualified name")),
        }
        if (data.flags & ABI_FLAG_DATA_MEMBER) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'M'));
        }
        crate::compat::cpp_try!(self.put_tags(data));
        Ok(())
    }
    fn encode_abbreviation(&mut self, abbreviation: &AbiNodeData) -> Result<(), EncoderError> {
        let code = abbreviation.code;
        crate::compat::cpp_try!(self.put_text(abi_standard_substitution_code(
            AbiStandardSubstitutionKind(code as u8),
        )));
        crate::compat::cpp_try!(self.put_tags(abbreviation));
        Ok(())
    }
    fn encode_template_args(&mut self, template_id: &AbiNodeData) -> Result<(), EncoderError> {
        let graph = self.graph();
        crate::compat::cpp_try!(self.put_byte(b'I'));
        for &item in graph.list_of(template_id) {
            crate::compat::cpp_try!(self.encode_template_arg(item));
        }
        crate::compat::cpp_try!(self.put_byte(b'E'));
        Ok(())
    }
    fn encode_template_arg(&mut self, arg: AbiNode) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(arg);
        match data.kind {
            ABI_NODE_LITERAL => crate::compat::cpp_try!(self.encode_literal(arg)),
            ABI_NODE_DECLARED_ARGUMENT => {
                for &item in graph.list_of(data) {
                    crate::compat::cpp_try!(self.encode_template_param_decl(item));
                }
                crate::compat::cpp_try!(self.encode_template_arg(data.a));
            }
            ABI_NODE_EXPRESSION_ARGUMENT => {
                crate::compat::cpp_try!(self.put_byte(b'X'));
                crate::compat::cpp_try!(self.encode_expression(data.a));
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_ARGUMENT_PACK => {
                crate::compat::cpp_try!(self.put_byte(b'J'));
                for &item in graph.list_of(data) {
                    crate::compat::cpp_try!(self.encode_template_arg(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_ENTITY_ARGUMENT => {
                if (data.flags & ABI_FLAG_ADDRESS_OF) != 0 {
                    crate::compat::cpp_try!(self.put_text(c"Xad"));
                }
                crate::compat::cpp_try!(self.put_byte(b'L'));
                crate::compat::cpp_try!(self.encode_entity_reference(data.a));
                crate::compat::cpp_try!(self.put_byte(b'E'));
                if (data.flags & ABI_FLAG_ADDRESS_OF) != 0 {
                    crate::compat::cpp_try!(self.put_byte(b'E'));
                }
            }
            _ => crate::compat::cpp_try!(self.encode_type(arg)),
        }
        Ok(())
    }
    fn encode_template_param_decl(&mut self, declaration: AbiNode) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.check_stack());
        let graph = self.graph();
        let data = graph.node(declaration);
        if data.kind != ABI_NODE_TEMPLATE_PARAM_DECL {
            crate::compat::cpp_try!(fail(c"invalid ABI template parameter declaration"));
        }
        if (data.flags & ABI_FLAG_PACK) != 0 {
            crate::compat::cpp_try!(self.put_text(c"Tp"));
        }
        match AbiTemplateParamDeclKind(data.code) {
            ABI_PARAM_DECL_TYPE => crate::compat::cpp_try!(self.put_text(c"Ty")),
            ABI_PARAM_DECL_NON_TYPE => {
                crate::compat::cpp_try!(self.put_text(c"Tn"));
                crate::compat::cpp_try!(self.encode_type(data.a));
            }
            ABI_PARAM_DECL_TEMPLATE => {
                crate::compat::cpp_try!(self.put_text(c"Tt"));
                for &item in graph.list_of(data) {
                    crate::compat::cpp_try!(self.encode_template_param_decl(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            _ => crate::compat::cpp_try!(fail(c"invalid ABI template parameter declaration",)),
        }
        Ok(())
    }
    fn encode_literal(&mut self, literal: AbiNode) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(literal);
        crate::compat::cpp_try!(self.put_byte(b'L'));
        crate::compat::cpp_try!(self.encode_type(data.a));
        let ty = graph.node(data.a);
        let value = graph.value(literal);
        let builtin = ty.kind == ABI_NODE_BUILTIN;
        if (data.flags & ABI_FLAG_FLOATING) != 0 {
            const kDigits: &[u8; 16] = b"0123456789abcdef";
            let digits = if builtin && ty.code == ABI_BUILTIN_TYPE_FLOAT.0 as u16 {
                8
            } else {
                16
            };
            for i in (0..digits).rev() {
                crate::compat::cpp_try!(
                    self.put_byte(kDigits[((value as u64 >> (4 * i)) & 0xf) as usize])
                );
            }
        } else if (data.flags & ABI_FLAG_NO_VALUE) != 0 {
        } else if (data.flags & ABI_FLAG_UNSIGNED_VALUE) != 0
            || (builtin && abi_builtin_type_is_unsigned(AbiBuiltinTypeKind(ty.code as u8)))
        {
            crate::compat::cpp_try!(self.put_number(value as u64));
        } else {
            crate::compat::cpp_try!(self.put_signed(value));
        }
        crate::compat::cpp_try!(self.put_byte(b'E'));
        Ok(())
    }
    fn encode_template_param(&mut self, param: &AbiNodeData) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.put_byte(b'T'));
        if param.b != 0 {
            crate::compat::cpp_try!(self.put_byte(b'L'));
            crate::compat::cpp_try!(self.put_number((param.b - 1) as u64));
            crate::compat::cpp_try!(self.put_byte(b'_'));
        }
        if param.a != 0 {
            crate::compat::cpp_try!(self.put_number((param.a - 1) as u64));
        }
        crate::compat::cpp_try!(self.put_byte(b'_'));
        Ok(())
    }
}

impl Encoding<'_> {
    fn encode_expression(&mut self, expression: AbiNode) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.check_stack());
        let graph = self.graph();
        let data = graph.node(expression);
        let items = graph.list_of(data);
        match data.kind {
            ABI_NODE_TEMPLATE_PARAM => {
                crate::compat::cpp_try!(self.encode_template_param(data))
            }
            ABI_NODE_FUNCTION_PARAM => {
                if (data.flags & ABI_FLAG_THIS) != 0 {
                    crate::compat::cpp_try!(self.put_text(c"fpT"));
                    return Ok(());
                }
                if data.b == 0 {
                    crate::compat::cpp_try!(self.put_text(c"fp"));
                } else {
                    crate::compat::cpp_try!(self.put_text(c"fL"));
                    crate::compat::cpp_try!(self.put_number((data.b - 1) as u64));
                    crate::compat::cpp_try!(self.put_byte(b'p'));
                }
                if data.a != 0 {
                    crate::compat::cpp_try!(self.put_number((data.a - 1) as u64));
                }
                crate::compat::cpp_try!(self.put_byte(b'_'));
            }
            ABI_NODE_LITERAL => crate::compat::cpp_try!(self.encode_literal(expression)),
            ABI_NODE_OPERATION => {
                crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                if data.code == abi_pack_operation_code(b's' as i8, b'P' as i8) {
                    for &argument in items {
                        crate::compat::cpp_try!(self.encode_template_arg(argument));
                    }
                    crate::compat::cpp_try!(self.put_byte(b'E'));
                    return Ok(());
                }
                if (data.flags & ABI_FLAG_PREFIX) != 0 {
                    crate::compat::cpp_try!(self.put_byte(b'_'));
                }
                for &item in items {
                    crate::compat::cpp_try!(self.encode_expression(item));
                }
            }
            ABI_NODE_CALL => {
                crate::compat::cpp_try!(self.put_text(
                    if (data.flags & ABI_FLAG_PARENTHESIZED) != 0 {
                        c"cp"
                    } else {
                        c"cl"
                    },
                ));
                for &item in graph.list_of(data) {
                    crate::compat::cpp_try!(self.encode_expression(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_CAST => {
                crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                crate::compat::cpp_try!(self.encode_type(data.a));
                crate::compat::cpp_try!(self.encode_expression(data.b));
            }
            ABI_NODE_UNRESOLVED_NAME => {
                if graph.kind(data.a) == ABI_NODE_OPERATOR_NAME {
                    crate::compat::cpp_try!(self.put_text(c"on"));
                    crate::compat::cpp_try!(self.put_text(abi_terminal_code(AbiTerminalKind(
                        graph.node(data.a).code as u8
                    ),)));
                } else {
                    crate::compat::cpp_try!(self.put_source_name(data.a));
                }
                if data.list_size != 0 {
                    crate::compat::cpp_try!(self.encode_template_args(data));
                }
            }
            ABI_NODE_VENDOR_EXPRESSION => {
                crate::compat::cpp_try!(self.put_byte(b'u'));
                crate::compat::cpp_try!(self.put_source_name(data.a));
                for &item in graph.list_of(data) {
                    crate::compat::cpp_try!(self.encode_template_arg(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_SIZEOF_TYPE => {
                if data.code == 0 {
                    crate::compat::cpp_try!(self.put_text(c"st"));
                } else {
                    crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                    crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                }
                crate::compat::cpp_try!(self.encode_type(data.a));
            }
            ABI_NODE_SCOPED_MEMBER => {
                if graph.kind(data.a) == ABI_NODE_UNRESOLVED_PREFIX {
                    crate::compat::cpp_try!(self.encode_unresolved_prefix(data.a));
                } else {
                    crate::compat::cpp_try!(self.put_text(c"sr"));
                    crate::compat::cpp_try!(self.encode_type(data.a));
                    if (data.flags & ABI_FLAG_CLOSE_QUALIFIER) != 0 {
                        crate::compat::cpp_try!(self.put_byte(b'E'));
                    }
                }
                crate::compat::cpp_try!(self.put_source_name(data.b));
                if data.list_size != 0 {
                    crate::compat::cpp_try!(self.encode_template_args(data));
                }
            }
            ABI_NODE_MEMBER_ACCESS => {
                crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                crate::compat::cpp_try!(self.encode_expression(data.a));
                crate::compat::cpp_try!(self.put_source_name(data.b));
                if data.list_size != 0 {
                    crate::compat::cpp_try!(self.encode_template_args(data));
                }
            }
            ABI_NODE_ENTITY_REFERENCE => {
                crate::compat::cpp_try!(self.put_byte(b'L'));
                crate::compat::cpp_try!(self.encode_entity_reference(data.a));
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_SUBOBJECT => {
                crate::compat::cpp_try!(self.put_text(c"so"));
                crate::compat::cpp_try!(self.encode_type(data.a));
                crate::compat::cpp_try!(self.encode_expression(data.b));
                if data.c != ABI_NONE {
                    crate::compat::cpp_try!(self.put_signed(graph.value(data.c)));
                }
                for &item in items {
                    crate::compat::cpp_try!(self.put_byte(b'_'));
                    if item != 0 {
                        crate::compat::cpp_try!(self.put_number((item - 1) as u64));
                    }
                }
                if (data.flags & ABI_FLAG_ONE_PAST) != 0 {
                    crate::compat::cpp_try!(self.put_byte(b'p'));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_EXPRESSION_LIST => {
                crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                if data.code == abi_pack_operation_code(b'd' as i8, b'i' as i8) {
                    crate::compat::cpp_try!(self.put_source_name(data.a));
                    let initializer = items[0];
                    crate::compat::cpp_try!(self.encode_expression(initializer));
                    return Ok(());
                }
                if data.a != ABI_NONE {
                    crate::compat::cpp_try!(self.encode_type(data.a));
                }
                if data.code == abi_pack_operation_code(b'c' as i8, b'v' as i8) {
                    crate::compat::cpp_try!(self.put_byte(b'_'));
                }
                for &item in items {
                    crate::compat::cpp_try!(self.encode_expression(item));
                }
                crate::compat::cpp_try!(self.put_byte(b'E'));
            }
            ABI_NODE_ALLOCATION => {
                if (data.flags & ABI_FLAG_GLOBAL) != 0 {
                    crate::compat::cpp_try!(self.put_text(c"gs"));
                }
                crate::compat::cpp_try!(self.put_byte((data.code >> 8) as u8));
                crate::compat::cpp_try!(self.put_byte((data.code & 0xff) as u8));
                for &item in items {
                    crate::compat::cpp_try!(self.encode_expression(item));
                }
                if data.a == ABI_NONE {
                    return Ok(());
                }
                crate::compat::cpp_try!(self.put_byte(b'_'));
                crate::compat::cpp_try!(self.encode_type(data.a));
                if data.b != ABI_NONE {
                    crate::compat::cpp_try!(self.encode_expression(data.b));
                } else {
                    crate::compat::cpp_try!(self.put_byte(b'E'));
                }
            }
            _ => crate::compat::cpp_try!(fail(c"ABI node is not an expression")),
        }
        Ok(())
    }
    fn encode_unresolved_prefix(&mut self, prefix: AbiNode) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(prefix);
        let global = (data.flags & ABI_FLAG_GLOBAL) != 0;
        if global {
            crate::compat::cpp_try!(self.put_text(c"gs"));
        }
        if data.list_size == 0 && data.a == ABI_NONE {
            if !global {
                crate::compat::cpp_try!(fail(c"empty ABI unresolved qualifier"));
            }
            return Ok(());
        }
        crate::compat::cpp_try!(self.put_text(c"sr"));
        if data.list_size == 0 {
            crate::compat::cpp_try!(self.encode_type(data.a));
            return Ok(());
        }
        if data.a != ABI_NONE {
            crate::compat::cpp_try!(self.put_byte(b'N'));
            crate::compat::cpp_try!(self.encode_type(data.a));
        }
        for &level in graph.list_of(data) {
            let level_data = graph.node(level);
            if level_data.kind != ABI_NODE_UNRESOLVED_NAME
                || graph.kind(level_data.a) != ABI_NODE_STRING
            {
                crate::compat::cpp_try!(fail(c"invalid ABI unresolved qualifier level"));
            }
            crate::compat::cpp_try!(self.put_source_name(level_data.a));
            if level_data.list_size != 0 {
                crate::compat::cpp_try!(self.encode_template_args(level_data));
            }
        }
        crate::compat::cpp_try!(self.put_byte(b'E'));
        Ok(())
    }
    fn encode_encoding(&mut self, entity: AbiNode) -> Result<(), EncoderError> {
        let data = self.graph().node(entity);
        if data.kind == ABI_NODE_FUNCTION_ENCODING {
            crate::compat::cpp_try!(self.encode_name(data.a, data.code as u32));
            crate::compat::cpp_try!(self.encode_bare_function_type(entity));
            return Ok(());
        }
        if data.kind != ABI_NODE_NAME && data.kind != ABI_NODE_TEMPLATE_ID {
            crate::compat::cpp_try!(fail(c"ABI entity is neither a function nor a data name",));
        }
        crate::compat::cpp_try!(self.encode_name(entity, 0));
        Ok(())
    }
    fn encode_bare_function_type(&mut self, encoding: AbiNode) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(encoding);
        if data.b != ABI_NONE && graph.kind(data.a) == ABI_NODE_TEMPLATE_ID {
            let final_name = graph.node(data.a).a;
            let terminal = if graph.kind(final_name) == ABI_NODE_NAME {
                graph.kind(graph.node(final_name).b)
            } else {
                ABI_NODE_NONE
            };
            if terminal != ABI_NODE_CTOR_DTOR_NAME && terminal != ABI_NODE_CONVERSION_NAME {
                crate::compat::cpp_try!(self.encode_type(data.b));
            }
        }
        for &item in graph.list_of(data) {
            crate::compat::cpp_try!(self.encode_type(item));
        }
        if data.list_size == 0 && (data.flags & ABI_FLAG_VARIADIC) == 0 {
            crate::compat::cpp_try!(self.put_byte(b'v'));
        }
        if (data.flags & ABI_FLAG_VARIADIC) != 0 {
            crate::compat::cpp_try!(self.put_byte(b'z'));
        }
        Ok(())
    }
    fn encode_entity_reference(&mut self, entity: AbiNode) -> Result<(), EncoderError> {
        if let Some(stats) = self.stats() {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.entity_references = stats.entity_references.wrapping_add(1);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.entity_references.pre_increment();
            }
        }
        let graph = self.graph();
        if graph.kind(entity) == ABI_NODE_EXTERNAL_SYMBOL {
            let text = graph.text(graph.node(entity).a);
            crate::compat::cpp_try!(self.out().append(text));
            return Ok(());
        }
        crate::compat::cpp_try!(self.put_text(c"_Z"));
        crate::compat::cpp_try!(self.encode_encoding(entity));
        Ok(())
    }
    fn encode_context(&mut self, function_scope: AbiNode) -> Result<(), EncoderError> {
        let graph = self.graph();
        let data = graph.node(function_scope);
        if (data.flags & ABI_FLAG_RAW) != 0 {
            let text = graph.text(data.a);
            crate::compat::cpp_try!(self.out().append(text));
            return Ok(());
        }
        crate::compat::cpp_try!(self.put_byte(b'Z'));
        crate::compat::cpp_try!(self.encode_encoding(data.a));
        crate::compat::cpp_try!(self.put_byte(b'E'));
        if data.b != 0 {
            crate::compat::cpp_try!(self.put_byte(b'd'));
            if data.b > 1 {
                crate::compat::cpp_try!(self.put_number((data.b - 2) as u64));
            }
            crate::compat::cpp_try!(self.put_byte(b'_'));
        }
        Ok(())
    }
    fn encode_call_offset(&mut self, offset: &AbiCallOffset) -> Result<(), EncoderError> {
        crate::compat::cpp_try!(self.put_byte(if offset.is_virtual { b'v' } else { b'h' }));
        crate::compat::cpp_try!(self.put_signed(offset.offset));
        crate::compat::cpp_try!(self.put_byte(b'_'));
        if offset.is_virtual {
            crate::compat::cpp_try!(self.put_signed(offset.vcall_offset));
            crate::compat::cpp_try!(self.put_byte(b'_'));
        }
        Ok(())
    }
    fn encode_special(&mut self, target: &AbiTarget) -> Result<(), EncoderError> {
        match target.kind {
            ABI_TARGET_TYPEINFO => {
                crate::compat::cpp_try!(self.put_text(c"_ZTI"));
                crate::compat::cpp_try!(self.encode_type(target.node));
            }
            ABI_TARGET_TYPEINFO_NAME => {
                crate::compat::cpp_try!(self.put_text(c"_ZTS"));
                crate::compat::cpp_try!(self.encode_type(target.node));
            }
            ABI_TARGET_VTABLE => {
                crate::compat::cpp_try!(self.put_text(c"_ZTV"));
                crate::compat::cpp_try!(self.encode_type(target.node));
            }
            ABI_TARGET_VTT => {
                crate::compat::cpp_try!(self.put_text(c"_ZTT"));
                crate::compat::cpp_try!(self.encode_type(target.node));
            }
            ABI_TARGET_CONSTRUCTION_VTABLE => {
                crate::compat::cpp_try!(self.put_text(c"_ZTC"));
                crate::compat::cpp_try!(self.encode_type(target.node));
                crate::compat::cpp_try!(self.put_signed(target.offset));
                crate::compat::cpp_try!(self.put_byte(b'_'));
                crate::compat::cpp_try!(self.encode_type(target.base));
            }
            ABI_TARGET_TLS_WRAPPER => {
                crate::compat::cpp_try!(self.put_text(c"_ZTW"));
                crate::compat::cpp_try!(self.encode_name(target.node, 0));
            }
            ABI_TARGET_TLS_INIT => {
                crate::compat::cpp_try!(self.put_text(c"_ZTH"));
                crate::compat::cpp_try!(self.encode_name(target.node, 0));
            }
            ABI_TARGET_GUARD_VARIABLE => {
                crate::compat::cpp_try!(self.put_text(c"_ZGV"));
                crate::compat::cpp_try!(self.encode_name(target.node, 0));
            }
            ABI_TARGET_TEMPLATE_PARAMETER_OBJECT => {
                crate::compat::cpp_try!(self.put_text(c"_ZTA"));
                crate::compat::cpp_try!(self.encode_template_arg(target.node));
            }
            ABI_TARGET_THUNK => {
                crate::compat::cpp_try!(self.put_text(c"_ZT"));
                if target.has_result_adjustment {
                    crate::compat::cpp_try!(self.put_byte(b'c'));
                    crate::compat::cpp_try!(self.encode_call_offset(&target.this_adjustment));
                    crate::compat::cpp_try!(self.encode_call_offset(&target.result_adjustment));
                } else {
                    crate::compat::cpp_try!(self.encode_call_offset(&target.this_adjustment));
                }
                crate::compat::cpp_try!(self.encode_encoding(target.node));
            }
            _ => crate::compat::cpp_try!(fail(c"unsupported ABI target kind")),
        }
        Ok(())
    }
}

impl AbiEncoder {
    /// graph and stats are the graph and statistics this encoder was
    /// constructed with (the C++ reference and pointer members), borrowed for
    /// this call; other owners may change them between calls.
    pub fn encode(
        &mut self,
        graph: &AbiGraph,
        mut stats: Option<&mut AbiMangleStats>,
        target: &AbiTarget,
        out: &mut ByteString,
    ) -> Result<(), EncoderError> {
        debug_assert!(ptr::eq(graph, self.identities().0));
        debug_assert!(ptr::eq(
            stats.as_deref().map_or(ptr::null(), ptr::from_ref),
            self.identities().1
        ));
        let marker = 0u8;
        self.stack_base_ = ptr::addr_of!(marker) as usize;
        let mut this = Encoding::bind(self, graph, stats.as_deref_mut(), out);
        this.entries().clear();
        this.chain().clear();
        let start = this.out().len();
        match target.kind {
            ABI_TARGET_TYPE => crate::compat::cpp_try!(this.encode_type(target.node)),
            ABI_TARGET_ENTITY => {
                crate::compat::cpp_try!(this.put_text(c"_Z"));
                crate::compat::cpp_try!(this.encode_encoding(target.node));
            }
            ABI_TARGET_C_NAME => {
                let text = this.graph().text(target.node);
                crate::compat::cpp_try!(this.out().append(text));
            }
            _ => crate::compat::cpp_try!(this.encode_special(target)),
        }
        if let Some(stats) = stats {
            #[cfg(not(feature = "telemetry-off"))]
            {
                stats.output_bytes = stats.output_bytes.wrapping_add((out.len() - start) as u64);
            }
            #[cfg(feature = "telemetry-off")]
            {
                stats.output_bytes.add_value((out.len() - start) as u64);
            }
        }
        Ok(())
    }
}
