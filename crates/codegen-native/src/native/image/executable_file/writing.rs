//! Translation of dev/src/native/image/executable_file.cpp.
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::path_prefix;
use crate::compat::host_file::make_executable;
use crate::compat::{stdio, vector};
use crate::elf_format_h as object;
use crate::executable_file_h::{
    ExecutableLayout, layout_macho_executable, write_arm64_macho, write_macho_executable,
};
use crate::target_h::Target;
use crate::target_model_h::is_darwin;

const kBase: u64 = 0x400000;
fn page_size(target: Target) -> u64 {
    if target == Target::AArch64Linux {
        65536
    } else {
        4096
    }
}

fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

fn program_header(
    out: &mut Vec<u8>,
    type_: u32,
    flags: u32,
    offset: u64,
    address: u64,
    (file_bytes, memory_bytes): (u64, u64),
    align: u64,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(object::put32(out, type_ as u64));
    crate::compat::cpp_try!(object::put32(out, flags as u64));
    crate::compat::cpp_try!(object::put64(out, offset));
    crate::compat::cpp_try!(object::put64(out, address));
    crate::compat::cpp_try!(object::put64(out, address));
    crate::compat::cpp_try!(object::put64(out, file_bytes));
    crate::compat::cpp_try!(object::put64(out, memory_bytes));
    crate::compat::cpp_try!(object::put64(out, align));
    Ok(())
}

// Callers spell the header's default arguments (16, 1, 1, 64, Linux) explicitly.
pub fn layout_executable(
    (text_bytes, rodata_bytes, data_bytes, bss_bytes): (u64, u64, u64, u64),
    (text_align, rodata_align, data_align, bss_align): (u64, u64, u64, u64),
    target: Target,
) -> ExecutableLayout {
    if is_darwin(target) {
        return layout_macho_executable(
            (text_bytes, rodata_bytes, data_bytes, bss_bytes),
            (text_align, rodata_align, data_align, bss_align),
            target,
        );
    }
    let defaults = ExecutableLayout::default();
    let mut layout = ExecutableLayout { target, ..defaults };
    let page = page_size(target);
    layout.has_rodata = rodata_bytes != 0;
    layout.has_data = data_bytes != 0 || bss_bytes != 0;
    layout.headers =
        2 + if layout.has_rodata { 1 } else { 0 } + if layout.has_data { 1 } else { 0 };
    layout.text_offset = align_up(
        object::kElfHeaderBytes
            .wrapping_add(object::kProgramHeaderBytes.wrapping_mul(layout.headers)) as u64,
        if text_align > 16 { text_align } else { 16 },
    );
    let text_end = layout.text_offset.wrapping_add(text_bytes);
    layout.rodata_offset = align_up(
        text_end,
        if rodata_align > page {
            rodata_align
        } else {
            page
        },
    );
    let rodata_end = layout.rodata_offset.wrapping_add(rodata_bytes);
    layout.data_offset = align_up(
        if layout.has_rodata {
            rodata_end
        } else {
            text_end
        },
        if data_align > page { data_align } else { page },
    );
    layout.text_address = kBase.wrapping_add(layout.text_offset);
    layout.rodata_address = kBase.wrapping_add(layout.rodata_offset);
    layout.data_address = kBase.wrapping_add(layout.data_offset);
    layout.bss_address = align_up(
        layout.data_address.wrapping_add(data_bytes),
        if bss_align > 64 { bss_align } else { 64 },
    );
    layout
}

pub fn write_executable_file(
    path: &ByteString,
    layout: &ExecutableLayout,
    (text, rodata, data, bss_bytes): (&[u8], &[u8], &[u8], u64),
    entry: u64,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    if layout.target == Target::AArch64MacOS {
        return write_arm64_macho(path, layout, (text, rodata, data, bss_bytes), entry, error);
    }
    if layout.target == Target::MacOS {
        return write_macho_executable(path, layout, (text, rodata, data, bss_bytes), entry, error);
    }
    let page = page_size(layout.target);
    let text_end = layout.text_offset.wrapping_add(text.len() as u64);
    let mut out = Vec::new();
    crate::compat::cpp_try!(vector::reserve(&mut out, layout.text_offset as usize));
    crate::compat::cpp_try!(object::put_elf_ident(&mut out, 2));
    crate::compat::cpp_try!(object::put16(&mut out, object::kEtExec as u64));
    crate::compat::cpp_try!(object::put16(
        &mut out,
        if layout.target == Target::AArch64Linux {
            object::kEmAArch64
        } else {
            object::kEmX86_64
        } as u64,
    ));
    crate::compat::cpp_try!(object::put32(&mut out, 1));
    crate::compat::cpp_try!(object::put64(&mut out, entry));
    crate::compat::cpp_try!(object::put64(&mut out, object::kElfHeaderBytes as u64));
    crate::compat::cpp_try!(object::put64(&mut out, 0));
    crate::compat::cpp_try!(object::put32(&mut out, 0));
    crate::compat::cpp_try!(object::put16(&mut out, object::kElfHeaderBytes as u64));
    crate::compat::cpp_try!(object::put16(&mut out, object::kProgramHeaderBytes as u64));
    crate::compat::cpp_try!(object::put16(&mut out, layout.headers as u64));
    crate::compat::cpp_try!(object::put16(&mut out, 0));
    crate::compat::cpp_try!(object::put16(&mut out, 0));
    crate::compat::cpp_try!(object::put16(&mut out, 0));
    crate::compat::cpp_try!(program_header(
        &mut out,
        1,
        5,
        0,
        kBase,
        (text_end, text_end),
        page,
    ));
    if layout.has_rodata {
        crate::compat::cpp_try!(program_header(
            &mut out,
            1,
            4,
            layout.rodata_offset,
            layout.rodata_address,
            (rodata.len() as u64, rodata.len() as u64),
            page,
        ));
    }
    let mut data_file_bytes = data.len() as u64;
    while data_file_bytes > 0 && data[data_file_bytes as usize - 1] == 0 {
        data_file_bytes -= 1;
    }
    if layout.has_data {
        crate::compat::cpp_try!(program_header(
            &mut out,
            1,
            6,
            layout.data_offset,
            layout.data_address,
            (
                data_file_bytes,
                layout
                    .bss_address
                    .wrapping_add(bss_bytes)
                    .wrapping_sub(layout.data_address)
            ),
            page,
        ));
    }
    crate::compat::cpp_try!(program_header(&mut out, 0x6474e551, 6, 0, 0, (0, 0), 16));
    crate::compat::cpp_try!(vector::resize(&mut out, layout.text_offset as usize, 0));
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        *error = crate::compat::cpp_try!(ByteString::concat(b"cannot write ", path.as_bytes()));
        return Ok(false);
    };
    let mut position = 0u64;
    let mut written = true;
    let mut write = |bytes: &[u8], count: u64, position: &mut u64| {
        // The source's && must skip fwrite after the first short write.
        written = written && file.write(&bytes[..count as usize]) == count as usize;
        *position = position.wrapping_add(count);
    };
    // Rust closures cannot simultaneously hold &mut captures of position and
    // write. Pass those two borrowed captures for each original pad_to demand.
    let pad_to = |offset: u64, position: &mut u64, write: &mut dyn FnMut(&[u8], u64, &mut u64)| {
        static ZEROS: [u8; 256] = [0; 256];
        while *position < offset {
            let count = offset - *position;
            write(
                &ZEROS,
                if count < ZEROS.len() as u64 {
                    count
                } else {
                    ZEROS.len() as u64
                },
                position,
            );
        }
    };
    write(&out, out.len() as u64, &mut position);
    write(text, text.len() as u64, &mut position);
    if layout.has_rodata {
        pad_to(layout.rodata_offset, &mut position, &mut write);
        write(rodata, rodata.len() as u64, &mut position);
    }
    if layout.has_data {
        pad_to(layout.data_offset, &mut position, &mut write);
        write(data, data_file_bytes, &mut position);
    }
    // fclose consumes the stream even on failure.
    let closed = file.close() == 0;
    if !written || !closed {
        *error = crate::compat::cpp_try!(ByteString::concat(b"cannot write ", path.as_bytes()));
        return Ok(false);
    }
    make_executable(path_prefix(path));
    Ok(true)
}
