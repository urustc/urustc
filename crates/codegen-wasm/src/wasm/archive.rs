//! Translation of dev/src/wasm/archive.cpp.

use super::{
    archive_h::members,
    wasm_bytes_h::Bytes,
    wasm_mir_h::{Error, WasmError},
    wasm_object_h::{LinkInputs, Object},
    wasm_object_reader_h::read_object_bytes,
};
use crate::compat::{
    byte_string::ByteString,
    file_input::{FileInput, path_prefix, stat_path},
    sequence,
    stream::InputStreamBuffer,
    vector,
};

fn archive_objects(
    bytes: &Bytes,
    path: &ByteString,
    objects: &mut Vec<Object>,
) -> Result<(), Error> {
    let mut archive_members = Vec::new();
    let mut error = ByteString::new();
    if !members(&bytes.data, &mut archive_members, &mut error)? {
        let mut message = ByteString::concat(path.as_bytes(), b": ")?;
        message.append(error.as_bytes())?;
        return Err(WasmError::new(&message)?.into());
    }
    for member in &archive_members {
        let mut object = Object::default();
        let mut member_path = ByteString::concat(path.as_bytes(), b"(")?;
        member_path.append(member.name.as_bytes())?;
        member_path.append(b")")?;
        object.path = member_path;
        object.archive_member = true;
        let mut payload = Bytes::default();
        sequence::assign(
            &mut payload.data,
            &bytes.data[member.offset..member.offset + member.size],
        )?;
        read_object_bytes(&payload, &mut object)?;
        vector::push(objects, object)?;
    }
    Ok(())
}

pub fn read_link_file(path: &ByteString) -> Result<Bytes, Error> {
    let Some(mut file) = FileInput::open(path)? else {
        return Err(WasmError::new(&ByteString::concat(
            b"cannot read Wasm link input: ",
            path.as_bytes(),
        )?)?
        .into());
    };
    let mut bytes = Bytes::default();
    if let Some(status) = stat_path(path_prefix(path))
        && (status.mode & 0o170000) == 0o100000
        && status.size > 0
    {
        vector::reserve(&mut bytes.data, status.size as usize)?;
    }
    // C++ `char chunk[65536];` is not initialized; only extracted bytes are read.
    crate::compat::stream::with_read_chunk(|chunk| -> Result<(), Error> {
        let capacity = chunk.len();
        loop {
            // The original istream read catches streambuf exceptions, sets badbit
            // and leaves gcount at zero. Its default exception mask is empty.
            let extracted = match file.getn_into(chunk) {
                Ok(extracted) => extracted,
                Err(failure) => {
                    drop(failure);
                    return Err(WasmError::new(&ByteString::concat(
                        b"cannot read Wasm link input: ",
                        path.as_bytes(),
                    )?)?
                    .into());
                }
            };
            let count = extracted.len();
            vector::insert_copy(&mut bytes.data, extracted)?;
            if count != capacity {
                break;
            }
        }
        Ok(())
    })?;
    Ok(bytes)
}

pub fn read_link_inputs(
    path: &ByteString,
    inputs: &mut LinkInputs,
    once: bool,
) -> Result<(), Error> {
    let Some(status) = stat_path(path_prefix(path)) else {
        return Err(WasmError::new(&ByteString::concat(
            b"cannot read Wasm link input: ",
            path.as_bytes(),
        )?)?
        .into());
    };
    let identity = (status.device, status.inode);
    if once && inputs.files.contains(&identity) {
        return Ok(());
    }
    vector::push(&mut inputs.files, identity)?;
    let objects = &mut inputs.objects;
    let bytes = read_link_file(path)?;
    let magic = ByteString::from_bytes(&bytes.data[..8.min(bytes.data.len())])?;
    if magic.as_bytes() == b"!<arch>\n" {
        archive_objects(&bytes, path, objects)?;
    } else {
        let mut object = Object::default();
        object.path.assign(path.as_bytes())?;
        read_object_bytes(&bytes, &mut object)?;
        vector::push(objects, object)?;
    }
    Ok(())
}
