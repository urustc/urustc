//! Translation of dev/src/wasm/object_features.cpp.

use super::{
    wasm_mir_h::{Error, WasmError},
    wasm_object_h::Object,
};
use crate::compat::{bit_vector::BitVector, byte_string::ByteString, ordered_map::OrderedMap};

pub fn validate_link_features(objects: &[Object], active: &BitVector) -> Result<(), Error> {
    let mut used = OrderedMap::<ByteString, ()>::new();
    let mut forbidden = OrderedMap::<ByteString, ()>::new();
    for (i, object) in objects.iter().enumerate() {
        if active.get(i) {
            for (prefix, name) in &object.features {
                let features = if *prefix == b'+' {
                    &mut used
                } else {
                    &mut forbidden
                };
                features.insert_unique_copy(name, || ByteString::from_bytes(name.as_bytes()))?;
            }
        }
    }
    for features in [&mut used, &mut forbidden] {
        let bulk = ByteString::from_bytes(b"bulk-memory")?;
        if features.find_ref(&bulk).is_some() {
            let alias = ByteString::from_bytes(b"bulk-memory-opt")?;
            features.insert_set_copy(&b"bulk-memory-opt"[..], || Ok::<_, Error>(alias), false)?;
        }
        let reference = ByteString::from_bytes(b"reference-types")?;
        if features.find_ref(&reference).is_some() {
            let alias = ByteString::from_bytes(b"call-indirect-overlong")?;
            features.insert_set_copy(
                &b"call-indirect-overlong"[..],
                || Ok::<_, Error>(alias),
                false,
            )?;
        }
    }
    used.try_for_each_key(|feature| {
        if forbidden.find_ref(feature).is_some() {
            return Err(WasmError::new(&ByteString::concat(
                b"conflicting Wasm object feature: ",
                feature.as_bytes(),
            )?)?
            .into());
        }
        Ok(())
    })
}
