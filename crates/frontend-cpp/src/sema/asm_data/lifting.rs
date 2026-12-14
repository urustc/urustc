#![forbid(unsafe_code)]
//! Translation of dev/src/sema/asm_data.cpp.
use super::asm_data_h::AsmDataImage;
use crate::compat::{
    byte_string::{ByteString, StringError},
    process, vector,
};

fn MetadataName(name: &ByteString) -> bool {
    let name = name.as_bytes();
    if name.is_empty() || (name[0] >= b'0' && name[0] <= b'9') {
        return false;
    }
    for &c in name {
        if !(c.is_ascii_lowercase()
            || c.is_ascii_uppercase()
            || c.is_ascii_digit()
            || c == b'_'
            || c == b'.')
        {
            return false;
        }
    }
    let reserved: &[&[u8]] = &[
        b".text",
        b".data",
        b".bss",
        b".rodata",
        b".init",
        b".fini",
        b".init_array",
        b".fini_array",
        b".preinit_array",
        b".tdata",
        b".tbss",
        b".ctors",
        b".dtors",
        b".eh_frame",
        b".eh_frame_hdr",
        b".gcc_except_table",
        b".comment",
        b".dynamic",
        b".dynsym",
        b".dynstr",
        b".interp",
        b".hash",
        b".got",
        b".got.plt",
        b".plt",
        b".rela.dyn",
        b".rela.plt",
        b".symtab",
        b".strtab",
        b".shstrtab",
    ];
    for &section in reserved {
        if name == section {
            return false;
        }
    }
    !name.starts_with(b".gnu.")
}

struct DataLifter<'a> {
    // Reverse physical field order retains C++ destruction of stack_ first.
    stack_: Vec<i32>,
    section_: i32,
    pos_: usize,
    sections_: &'a mut Vec<AsmDataImage>,
    text_: &'a ByteString,
}

impl<'a> DataLifter<'a> {
    fn new(text: &'a ByteString, sections: &'a mut Vec<AsmDataImage>) -> Self {
        Self {
            text_: text,
            sections_: sections,
            pos_: 0,
            section_: -1,
            stack_: Vec::new(),
        }
    }

    fn space(&mut self) {
        while self.pos_ < self.text_.len()
            && (self.text_.as_bytes()[self.pos_] == b' '
                || self.text_.as_bytes()[self.pos_] == b'\t'
                || self.text_.as_bytes()[self.pos_] == b'\r')
        {
            self.pos_ += 1;
        }
    }

    fn take(&mut self, c: u8) -> bool {
        self.space();
        if self.pos_ == self.text_.len() || self.text_.as_bytes()[self.pos_] != c {
            return false;
        }
        self.pos_ += 1;
        true
    }

    fn word(&mut self) -> Result<ByteString, StringError> {
        self.space();
        let start = self.pos_;
        while self.pos_ < self.text_.len() {
            let c = self.text_.as_bytes()[self.pos_];
            if c == b' '
                || c == b'\t'
                || c == b'\r'
                || c == b'\n'
                || c == b';'
                || c == b','
                || c == b'#'
            {
                break;
            }
            self.pos_ += 1;
        }
        ByteString::from_bytes(&self.text_.as_bytes()[start..self.pos_])
    }

    fn quoted(&mut self, result: &mut ByteString) -> Result<bool, StringError> {
        if !self.take(b'"') {
            return Ok(false);
        }
        result.erase_suffix(0);
        while self.pos_ < self.text_.len() {
            let mut c = self.text_.as_bytes()[self.pos_];
            self.pos_ += 1;
            if c == b'"' {
                return Ok(true);
            }
            if c == b'\n' || c == 0 {
                return Ok(false);
            }
            if c == b'\\' {
                if self.pos_ == self.text_.len() {
                    return Ok(false);
                }
                c = self.text_.as_bytes()[self.pos_];
                self.pos_ += 1;
                if (b'0'..=b'7').contains(&c) {
                    let mut value = u32::from(c - b'0');
                    let mut n = 1;
                    while n < 3
                        && self.pos_ < self.text_.len()
                        && self.text_.as_bytes()[self.pos_] >= b'0'
                        && self.text_.as_bytes()[self.pos_] <= b'7'
                    {
                        value = value
                            .wrapping_mul(8)
                            .wrapping_add(u32::from(self.text_.as_bytes()[self.pos_] - b'0'));
                        self.pos_ += 1;
                        n += 1;
                    }
                    c = value as u8;
                } else if c == b'x' {
                    let first = self.pos_;
                    let mut value = 0u32;
                    while self.pos_ < self.text_.len() {
                        let digit = self.text_.as_bytes()[self.pos_];
                        let part = if digit.is_ascii_digit() {
                            u32::from(digit - b'0')
                        } else if (b'a'..=b'f').contains(&digit) {
                            u32::from(digit - b'a' + 10)
                        } else if (b'A'..=b'F').contains(&digit) {
                            u32::from(digit - b'A' + 10)
                        } else {
                            16
                        };
                        if part == 16 {
                            break;
                        }
                        value = value.wrapping_mul(16).wrapping_add(part);
                        self.pos_ += 1;
                    }
                    if self.pos_ == first {
                        return Ok(false);
                    }
                    c = value as u8;
                } else {
                    c = match c {
                        b'b' => 8,
                        b'f' => 12,
                        b'n' => b'\n',
                        b'r' => b'\r',
                        b't' => b'\t',
                        b'\\' | b'"' => c,
                        _ => return Ok(false),
                    };
                }
            }
            crate::compat::cpp_try!(result.push_back(c));
        }
        Ok(false)
    }

    fn number(&mut self, result: &mut i64) -> bool {
        self.space();
        let (value, consumed) =
            process::strtol_c23_terminated(&self.text_.as_bytes_with_nul()[self.pos_..], 0);
        #[cfg(target_os = "wasi")]
        let value = i64::from(value);
        *result = value;
        if consumed == 0 {
            return false;
        }
        self.pos_ += consumed;
        true
    }

    fn section(&mut self, push: bool) -> Result<bool, StringError> {
        let mut name = ByteString::new();
        let mut flags = ByteString::new();
        self.space();
        if self.pos_ < self.text_.len() && self.text_.as_bytes()[self.pos_] == b'"' {
            if !crate::compat::cpp_try!(self.quoted(&mut name)) {
                return Ok(false);
            }
        } else {
            name.move_assign(crate::compat::cpp_try!(self.word()));
        }
        if !MetadataName(&name) {
            return Ok(false);
        }
        if self.take(b',') {
            if !crate::compat::cpp_try!(self.quoted(&mut flags))
                || (!flags.as_bytes().is_empty()
                    && flags.as_bytes() != b"MS"
                    && flags.as_bytes() != b"SM")
            {
                return Ok(false);
            }
            if self.take(b',') {
                let r#type = crate::compat::cpp_try!(self.word());
                if r#type.as_bytes() != b"@progbits" && r#type.as_bytes() != b"%progbits" {
                    return Ok(false);
                }
                if self.take(b',') {
                    let mut size = 0;
                    if flags.as_bytes().is_empty() || !self.number(&mut size) || size != 1 {
                        return Ok(false);
                    }
                } else if !flags.as_bytes().is_empty() {
                    return Ok(false);
                }
            } else if !flags.as_bytes().is_empty() {
                return Ok(false);
            }
        }
        if push {
            crate::compat::cpp_try!(vector::push(&mut self.stack_, self.section_));
        }
        self.section_ = self.sections_.len() as i32;
        let copy = crate::compat::cpp_try!(ByteString::from_bytes(name.as_bytes()));
        crate::compat::cpp_try!(vector::push(
            self.sections_,
            AsmDataImage {
                name: copy,
                bytes: Vec::new(),
                strings: !flags.as_bytes().is_empty(),
            },
        ));
        Ok(true)
    }

    fn data(&mut self, terminate: bool) -> Result<bool, StringError> {
        if self.section_ < 0 {
            return Ok(false);
        }
        loop {
            {
                let mut text = ByteString::new();
                if !crate::compat::cpp_try!(self.quoted(&mut text)) {
                    return Ok(false);
                }
                let bytes = &mut self.sections_[self.section_ as usize].bytes;
                crate::compat::cpp_try!(vector::insert_copy(bytes, text.as_bytes()));
                if terminate {
                    crate::compat::cpp_try!(vector::push(bytes, 0));
                }
            }
            if !self.take(b',') {
                break;
            }
        }
        Ok(true)
    }

    fn bytes(&mut self) -> Result<bool, StringError> {
        if self.section_ < 0 {
            return Ok(false);
        }
        loop {
            let mut value = 0;
            if !self.number(&mut value) || !(-128..=255).contains(&value) {
                return Ok(false);
            }
            crate::compat::cpp_try!(vector::push(
                &mut self.sections_[self.section_ as usize].bytes,
                value as u8,
            ));
            if !self.take(b',') {
                break;
            }
        }
        Ok(true)
    }

    fn end(&mut self) -> bool {
        self.space();
        if self.pos_ < self.text_.len() && self.text_.as_bytes()[self.pos_] == b'#' {
            while self.pos_ < self.text_.len() && self.text_.as_bytes()[self.pos_] != b'\n' {
                self.pos_ += 1;
            }
        }
        self.pos_ == self.text_.len() || self.take(b'\n') || self.take(b';')
    }

    fn run(&mut self) -> Result<bool, StringError> {
        while self.pos_ < self.text_.len() {
            self.space();
            if self.pos_ == self.text_.len() {
                break;
            }
            if self.text_.as_bytes()[self.pos_] == b'\n'
                || self.text_.as_bytes()[self.pos_] == b';'
                || self.text_.as_bytes()[self.pos_] == b'#'
            {
                if !self.end() {
                    return Ok(false);
                }
                continue;
            }
            let directive = crate::compat::cpp_try!(self.word());
            let mut ok = false;
            if directive.as_bytes() == b".pushsection" || directive.as_bytes() == b".section" {
                ok = crate::compat::cpp_try!(self.section(directive.as_bytes() == b".pushsection"));
            } else if directive.as_bytes() == b".popsection" && !self.stack_.is_empty() {
                self.section_ = *self.stack_.last().unwrap();
                self.stack_.pop();
                ok = true;
            } else if directive.as_bytes() == b".ascii"
                || directive.as_bytes() == b".asciz"
                || directive.as_bytes() == b".string"
            {
                ok = crate::compat::cpp_try!(self.data(directive.as_bytes() != b".ascii"));
            } else if directive.as_bytes() == b".byte" {
                ok = crate::compat::cpp_try!(self.bytes());
            }
            if !ok || !self.end() {
                return Ok(false);
            }
        }
        Ok(self.stack_.is_empty() && self.section_ == -1)
    }
}

/// Read/write relationship of the original two string parameters. The C++
/// also permits one string to be the input and, only after parsing, the error.
pub enum AsmDataText<'a> {
    Separate {
        input: &'a ByteString,
        error: &'a mut ByteString,
    },
    InPlace(&'a mut ByteString),
}
pub fn LiftAsmData(
    mut text: AsmDataText<'_>,
    sections: &mut Vec<AsmDataImage>,
) -> Result<bool, StringError> {
    let accepted = {
        let input = match &text {
            AsmDataText::Separate { input, .. } => *input,
            AsmDataText::InPlace(input) => &**input,
        };
        crate::compat::cpp_try!(DataLifter::new(input, sections).run())
    };
    if accepted {
        return Ok(true);
    }
    let error = match &mut text {
        AsmDataText::Separate { error, .. } | AsmDataText::InPlace(error) => error,
    };
    crate::compat::cpp_try!(
        error.assign(b"namespace asm outside custom nonloaded PROGBITS section/data directives")
    );
    Ok(false)
}
