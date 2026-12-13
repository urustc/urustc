//! Translation of dev/src/native/image/macho_executable.cpp.
use crate::compat::BadAlloc;
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::path_prefix;
use crate::compat::host_file::make_executable;
use crate::compat::{stdio, vector};
use crate::executable_file_h::ExecutableLayout;
use crate::target_h::Target;
use std::ffi::CStr;

const kBase: u64 = 0x100000000;

pub(super) fn align_up(value: u64, align: u64) -> u64 {
    value.wrapping_add(align).wrapping_sub(1) & !align.wrapping_sub(1)
}

pub(super) fn put(out: &mut Vec<u8>, value: u64, width: u32) -> Result<(), BadAlloc> {
    for i in 0..width {
        crate::compat::cpp_try!(vector::push(out, (value >> (8 * i)) as u8));
    }
    Ok(())
}

fn name(out: &mut Vec<u8>, text: &CStr) -> Result<(), BadAlloc> {
    let text = text.to_bytes_with_nul();
    let mut at = 0;
    for _i in 0..16 {
        crate::compat::cpp_try!(vector::push(out, text[at]));
        if text[at] != 0 {
            at += 1;
        }
    }
    Ok(())
}

pub(super) fn segment(
    out: &mut Vec<u8>,
    name_text: &CStr,
    (address, memory): (u64, u64),
    (offset, bytes): (u64, u64),
    protection: u32,
    sections: u32,
    flags: u32,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(put(out, 0x19, 4));
    crate::compat::cpp_try!(put(
        out,
        72u32.wrapping_add(sections.wrapping_mul(80)) as u64,
        4,
    ));
    crate::compat::cpp_try!(name(out, name_text));
    crate::compat::cpp_try!(put(out, address, 8));
    crate::compat::cpp_try!(put(out, memory, 8));
    crate::compat::cpp_try!(put(out, offset, 8));
    crate::compat::cpp_try!(put(out, bytes, 8));
    crate::compat::cpp_try!(put(out, protection as u64, 4));
    crate::compat::cpp_try!(put(out, protection as u64, 4));
    crate::compat::cpp_try!(put(out, sections as u64, 4));
    crate::compat::cpp_try!(put(out, flags as u64, 4));
    Ok(())
}

pub(super) fn section(
    out: &mut Vec<u8>,
    name_text: &CStr,
    segment_text: &CStr,
    address: u64,
    bytes: u64,
    offset: u64,
    flags: u32,
) -> Result<(), BadAlloc> {
    crate::compat::cpp_try!(name(out, name_text));
    crate::compat::cpp_try!(name(out, segment_text));
    crate::compat::cpp_try!(put(out, address, 8));
    crate::compat::cpp_try!(put(out, bytes, 8));
    crate::compat::cpp_try!(put(out, offset, 4));
    crate::compat::cpp_try!(put(out, 0, 4)); // addresses already honor the largest input alignment
    crate::compat::cpp_try!(put(out, 0, 4));
    crate::compat::cpp_try!(put(out, 0, 4));
    crate::compat::cpp_try!(put(out, flags as u64, 4));
    crate::compat::cpp_try!(put(out, 0, 4));
    crate::compat::cpp_try!(put(out, 0, 4));
    crate::compat::cpp_try!(put(out, 0, 4));
    Ok(())
}

pub fn layout_macho_executable(
    (text_bytes, rodata_bytes, data_bytes, bss_bytes): (u64, u64, u64, u64),
    (text_align, rodata_align, data_align, bss_align): (u64, u64, u64, u64),
    target: Target,
) -> ExecutableLayout {
    let defaults = ExecutableLayout::default();
    let mut layout = ExecutableLayout { target, ..defaults };
    let kPage = if target == Target::AArch64MacOS {
        16384
    } else {
        4096
    };
    layout.has_rodata = rodata_bytes != 0;
    layout.has_data = data_bytes != 0 || bss_bytes != 0;
    layout.text_offset = align_up(kPage, text_align.max(16));
    layout.text_address = kBase.wrapping_add(layout.text_offset);
    layout.rodata_offset = align_up(
        layout.text_offset.wrapping_add(text_bytes),
        kPage.max(rodata_align),
    );
    layout.rodata_address = kBase.wrapping_add(layout.rodata_offset);
    layout.data_offset = align_up(
        if layout.has_rodata {
            layout.rodata_offset.wrapping_add(rodata_bytes)
        } else {
            layout.text_offset.wrapping_add(text_bytes)
        },
        kPage.max(data_align),
    );
    layout.data_address = kBase.wrapping_add(layout.data_offset);
    layout.bss_address = align_up(
        layout.data_address.wrapping_add(data_bytes),
        64u64.max(bss_align),
    );
    layout
}

pub fn write_macho_executable(
    path: &ByteString,
    layout: &ExecutableLayout,
    (text, rodata, data, bss_bytes): (&[u8], &[u8], &[u8], u64),
    entry: u64,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let kPage = 4096;
    let mut out = Vec::new();
    let commands = 72
        + 152
        + if layout.has_rodata { 152 } else { 0 }
        + if layout.has_data { 232 } else { 0 }
        + 184
        + 24;
    crate::compat::cpp_try!(put(&mut out, 0xfeedfacf, 4));
    crate::compat::cpp_try!(put(&mut out, 0x01000007, 4));
    crate::compat::cpp_try!(put(&mut out, 3, 4));
    crate::compat::cpp_try!(put(&mut out, 2, 4)); // MH_EXECUTE
    crate::compat::cpp_try!(put(
        &mut out,
        4 + if layout.has_rodata { 1 } else { 0 } + if layout.has_data { 1 } else { 0 },
        4,
    ));
    crate::compat::cpp_try!(put(&mut out, commands, 4));
    crate::compat::cpp_try!(put(&mut out, 1, 4)); // MH_NOUNDEFS
    crate::compat::cpp_try!(put(&mut out, 0, 4));
    crate::compat::cpp_try!(segment(
        &mut out,
        c"__PAGEZERO",
        (0, kBase),
        (0, 0),
        0,
        0,
        0
    ));
    crate::compat::cpp_try!(segment(
        &mut out,
        c"__TEXT",
        (
            kBase,
            align_up(layout.text_offset.wrapping_add(text.len() as u64), kPage)
        ),
        (0, layout.text_offset.wrapping_add(text.len() as u64)),
        5,
        1,
        0,
    ));
    crate::compat::cpp_try!(section(
        &mut out,
        c"__text",
        c"__TEXT",
        layout.text_address,
        text.len() as u64,
        layout.text_offset,
        0x80000400,
    ));
    if layout.has_rodata {
        crate::compat::cpp_try!(segment(
            &mut out,
            c"__RODATA",
            (layout.rodata_address, align_up(rodata.len() as u64, kPage)),
            (layout.rodata_offset, rodata.len() as u64),
            1,
            1,
            0,
        ));
        crate::compat::cpp_try!(section(
            &mut out,
            c"__const",
            c"__RODATA",
            layout.rodata_address,
            rodata.len() as u64,
            layout.rodata_offset,
            0,
        ));
    }
    let mut initialized = data.len() as u64;
    while initialized != 0 && data[initialized as usize - 1] == 0 {
        initialized -= 1;
    }
    if layout.has_data {
        crate::compat::cpp_try!(segment(
            &mut out,
            c"__DATA",
            (
                layout.data_address,
                align_up(
                    layout
                        .bss_address
                        .wrapping_add(bss_bytes)
                        .wrapping_sub(layout.data_address),
                    kPage,
                )
            ),
            (layout.data_offset, initialized),
            3,
            2,
            0,
        ));
        crate::compat::cpp_try!(section(
            &mut out,
            c"__data",
            c"__DATA",
            layout.data_address,
            initialized,
            layout.data_offset,
            0,
        ));
        crate::compat::cpp_try!(section(
            &mut out,
            c"__bss",
            c"__DATA",
            layout.data_address.wrapping_add(initialized),
            layout
                .bss_address
                .wrapping_add(bss_bytes)
                .wrapping_sub(layout.data_address)
                .wrapping_sub(initialized),
            0,
            1,
        ));
    }
    crate::compat::cpp_try!(put(&mut out, 5, 4)); // LC_UNIXTHREAD, x86_THREAD_STATE64
    crate::compat::cpp_try!(put(&mut out, 184, 4));
    crate::compat::cpp_try!(put(&mut out, 4, 4));
    crate::compat::cpp_try!(put(&mut out, 42, 4));
    for i in 0..21 {
        crate::compat::cpp_try!(put(
            &mut out,
            if i == 16 {
                entry
            } else if i == 17 {
                0x202
            } else if i == 18 {
                0x2b
            } else {
                0
            },
            8,
        ));
    }
    crate::compat::cpp_try!(put(&mut out, 0x32, 4)); // LC_BUILD_VERSION
    crate::compat::cpp_try!(put(&mut out, 24, 4));
    crate::compat::cpp_try!(put(&mut out, 1, 4));
    crate::compat::cpp_try!(put(&mut out, 0x000a0f00, 4));
    crate::compat::cpp_try!(put(&mut out, 0, 4));
    crate::compat::cpp_try!(put(&mut out, 0, 4));
    crate::compat::cpp_try!(vector::resize(&mut out, layout.text_offset as usize, 0));
    crate::compat::cpp_try!(vector::insert_copy(&mut out, text));
    if layout.has_rodata {
        crate::compat::cpp_try!(vector::resize(&mut out, layout.rodata_offset as usize, 0,));
        crate::compat::cpp_try!(vector::insert_copy(&mut out, rodata));
    }
    if layout.has_data {
        crate::compat::cpp_try!(vector::resize(&mut out, layout.data_offset as usize, 0));
        crate::compat::cpp_try!(vector::insert_copy(&mut out, &data[..initialized as usize],));
    }
    let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") else {
        *error = crate::compat::cpp_try!(ByteString::concat(b"cannot write ", path.as_bytes()));
        return Ok(false);
    };
    let written = file.write(&out) == out.len();
    // fclose consumes the stream even on failure.
    let closed = file.close() == 0;
    if !written || !closed || make_executable(path_prefix(path)) != 0 {
        *error = crate::compat::cpp_try!(ByteString::concat(
            b"cannot write executable ",
            path.as_bytes(),
        ));
        return Ok(false);
    }
    Ok(true)
}
