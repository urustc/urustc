//! Translation of dev/src/native/image/arm64_macho.cpp.
use super::executable_file_h::ExecutableLayout;
use super::macho_image_h::{align_up, put, section, segment};
use super::macho_signature_h::{append_macho_signature, macho_signature_size, set_macho_uuid};
use crate::compat::byte_string::{ByteString, StringError};
use crate::compat::file_input::path_prefix;
use crate::compat::host_file::make_executable;
use crate::compat::{BadAlloc, algorithm, sort, stdio, vector};
use std::ffi::CStr;

const page: u64 = 16384;
const base: u64 = 0x100000000;

fn words(out: &mut Vec<u8>, values: &[u32]) -> Result<(), BadAlloc> {
    for &value in values {
        put(out, value as u64, 4)?;
    }
    Ok(())
}

fn path_command(out: &mut Vec<u8>, path: &CStr, library: bool) -> Result<(), BadAlloc> {
    let header = if library { 24 } else { 12 };
    let size = align_up(header as u64 + path.to_bytes().len() as u64 + 1, 8) as usize;
    let start = out.len();
    words(out, &[if library { 0xc } else { 0xe }, size as u32, header])?;
    if library {
        words(out, &[2, 0x10000, 0x10000])?;
    }
    vector::insert_copy(out, path.to_bytes())?;
    vector::resize(out, start + size, 0)
}

fn rebase_stream(layout: &ExecutableLayout) -> Result<Vec<u8>, BadAlloc> {
    let mut result = Vec::new();
    if layout.rebases.is_empty() {
        return Ok(result);
    }
    vector::push(&mut result, 0x11)?; // REBASE_TYPE_POINTER
    let mut addresses = Vec::new();
    vector::insert_copy(&mut addresses, &layout.rebases)?;
    sort::sort(&mut addresses, |a, b| a < b);
    let end = algorithm::unique(&mut addresses);
    addresses.truncate(end);
    for address in addresses.iter().copied() {
        let data = layout.has_data && address >= layout.data_address;
        vector::push(
            &mut result,
            0x20 | if data {
                2 + u8::from(layout.has_rodata)
            } else {
                2
            },
        )?;
        let mut offset = address.wrapping_sub(if data {
            layout.data_address
        } else {
            layout.rodata_address
        });
        loop {
            let low = offset & 127;
            offset >>= 7;
            vector::push(&mut result, (low | if offset != 0 { 128 } else { 0 }) as u8)?;
            if offset == 0 {
                break;
            }
        }
        vector::push(&mut result, 0x51)?; // DO_REBASE_IMM_TIMES(1)
    }
    vector::push(&mut result, 0)?;
    Ok(result)
}

struct ImageSizes {
    text: u64,
    rodata: u64,
    data: u64,
    bss: u64,
    text_file: u64,
    rodata_file: u64,
    data_file: u64,
    data_memory: u64,
    link_file: u64,
    link_address: u64,
}

fn load_segments(
    out: &mut Vec<u8>,
    l: &ExecutableLayout,
    s: &ImageSizes,
    end: u64,
) -> Result<(), BadAlloc> {
    segment(out, c"__PAGEZERO", (0, base), (0, 0), 0, 0, 0)?;
    segment(
        out,
        c"__TEXT",
        (base, s.text_file),
        (0, s.text_file),
        5,
        1,
        0,
    )?;
    section(
        out,
        c"__text",
        c"__TEXT",
        l.text_address,
        s.text,
        l.text_offset,
        0x80000400,
    )?;
    if l.has_rodata {
        segment(
            out,
            c"__DATA_CONST",
            (l.rodata_address, s.rodata_file),
            (l.rodata_offset, s.rodata_file),
            3,
            1,
            0x10,
        )?;
        section(
            out,
            c"__const",
            c"__DATA_CONST",
            l.rodata_address,
            s.rodata,
            l.rodata_offset,
            0,
        )?;
    }
    if l.has_data {
        segment(
            out,
            c"__DATA",
            (l.data_address, s.data_memory),
            (l.data_offset, s.data_file),
            3,
            2,
            0,
        )?;
        section(
            out,
            c"__data",
            c"__DATA",
            l.data_address,
            s.data,
            l.data_offset,
            0,
        )?;
        section(out, c"__bss", c"__DATA", l.bss_address, s.bss, 0, 1)?;
    }
    segment(
        out,
        c"__LINKEDIT",
        (
            s.link_address,
            align_up(end.wrapping_sub(s.link_file), page),
        ),
        (s.link_file, end.wrapping_sub(s.link_file)),
        1,
        0,
        0,
    )
}

pub fn write_arm64_macho(
    path: &ByteString,
    l: &ExecutableLayout,
    (text, rodata, data, bss): (&[u8], &[u8], &[u8], u64),
    entry: u64,
    error: &mut ByteString,
) -> Result<bool, StringError> {
    let rebases = rebase_stream(l)?;
    let mut s = ImageSizes {
        text: text.len() as u64,
        rodata: rodata.len() as u64,
        data: data.len() as u64,
        bss,
        text_file: align_up(l.text_offset.wrapping_add(text.len() as u64), page),
        rodata_file: align_up(rodata.len() as u64, page),
        data_file: align_up(data.len() as u64, page),
        data_memory: align_up(
            l.bss_address.wrapping_add(bss).wrapping_sub(l.data_address),
            page,
        ),
        link_file: 0,
        link_address: 0,
    };
    s.link_file = if l.has_data {
        l.data_offset.wrapping_add(s.data_file)
    } else if l.has_rodata {
        l.rodata_offset.wrapping_add(s.rodata_file)
    } else {
        s.text_file
    };
    s.link_address = if l.has_data {
        l.data_address.wrapping_add(s.data_memory)
    } else {
        base.wrapping_add(s.link_file)
    };
    let strings = s.link_file.wrapping_add(rebases.len() as u64);
    let limit = align_up(strings.wrapping_add(1), 16);
    let sig = macho_signature_size(limit);
    if limit.wrapping_add(sig) >= u32::MAX as u64 {
        error.assign(b"arm64 Mach-O executable exceeds 4 GiB")?;
        return Ok(false);
    }
    let mut out = Vec::new();
    let cmd_count = 3 + u32::from(l.has_data) + u32::from(l.has_rodata) + 9;
    // MH_PIE | TWOLEVEL | DYLDLINK | NOUNDEFS
    words(
        &mut out,
        &[0xfeedfacf, 0x0100000c, 0, 2, cmd_count, 0, 0x200085, 0],
    )?;

    load_segments(&mut out, l, &s, limit.wrapping_add(sig))?;
    path_command(&mut out, c"/usr/lib/dyld", false)?;
    path_command(&mut out, c"/usr/lib/libSystem.B.dylib", true)?;
    words(&mut out, &[0x1b, 24])?; // LC_UUID
    let uuid = out.len();
    vector::resize(&mut out, uuid + 16, 0)?;
    words(&mut out, &[0x32, 24, 1, 0xb0000, 0xb0000, 0])?; // LC_BUILD_VERSION, macOS 11
    words(&mut out, &[0x80000028, 24])?;
    put(&mut out, entry.wrapping_sub(base), 8)?;
    put(&mut out, 0, 8)?;
    words(
        &mut out,
        &[
            0x80000022,
            48,
            if rebases.is_empty() {
                0
            } else {
                s.link_file as u32
            },
            rebases.len() as u32,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            0,
        ],
    )?;
    // Empty LC_SYMTAB and LC_DYSYMTAB.
    words(&mut out, &[2, 24, strings as u32, 0, strings as u32, 1])?;
    words(&mut out, &[11, 80])?;
    let dysymtab_end = out.len() + 72;
    vector::resize(&mut out, dysymtab_end, 0)?;
    words(&mut out, &[0x1d, 16, limit as u32, sig as u32])?;
    let commands = (out.len() - 32) as u32;
    for i in 0..4 {
        out[20 + i] = (commands >> (8 * i)) as u8;
    }
    vector::resize(&mut out, l.text_offset as usize, 0)?;
    vector::insert_copy(&mut out, text)?;
    if l.has_rodata {
        vector::resize(&mut out, l.rodata_offset as usize, 0)?;
        vector::insert_copy(&mut out, rodata)?;
    }
    if l.has_data {
        vector::resize(&mut out, l.data_offset as usize, 0)?;
        vector::insert_copy(&mut out, data)?;
    }
    vector::resize(&mut out, s.link_file as usize, 0)?;
    vector::insert_copy(&mut out, &rebases)?;
    vector::resize(&mut out, limit as usize, 0)?;
    set_macho_uuid(&mut out, uuid);
    append_macho_signature(&mut out, s.text_file)?;
    if let Some(mut file) = stdio::Stream::open_terminated(path.as_bytes_with_nul(), c"wb") {
        let written = file.write(&out) == out.len();
        // fclose consumes the stream even on failure.
        let closed = file.close() == 0;
        if closed && written && make_executable(path_prefix(path)) == 0 {
            return Ok(true);
        }
    }
    *error = ByteString::concat(b"cannot write Mach-O executable ", path.as_bytes())?;
    Ok(false)
}
