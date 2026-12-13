//! Translation of dev/src/support/unicode/identifier.cpp.

use super::identifier_h::{CharacterProperties, NfcCheck};
use crate::compat::algorithm::lower_bound;
use crate::compat::{BadAlloc, vector};

#[path = "compositions.rs"]
mod compositions;
#[path = "decompositions.rs"]
mod decompositions;
#[path = "properties.rs"]
mod properties;

use compositions::kCompositions;
use decompositions::kDecompositions;
use properties::{kLowProperties, kPageStarts, kProperties};

const kCodePointMask: u64 = (1 << 21) - 1;
const kLeadingJamo: u32 = 0x1100;
const kVowelJamo: u32 = 0x1161;
const kTrailingJamo: u32 = 0x11A7;
const kHangulSyllable: u32 = 0xAC00;
const kLeadCount: u32 = 19;
const kVowelCount: u32 = 21;
const kTrailCount: u32 = 28;
const kVowelAndTrailCount: u32 = kVowelCount * kTrailCount;
const kSyllableCount: u32 = kLeadCount * kVowelAndTrailCount;

#[derive(Clone, Copy, Default)]
struct Unit {
    code_point: u32,
    combining_class: u8,
}

fn CombiningClass(code_point: u32) -> u8 {
    if code_point < 0x80 {
        0
    } else {
        Properties(code_point).combining_class
    }
}

fn Decompose(code_point: u32, units: &mut Vec<Unit>) -> Result<(), BadAlloc> {
    if (kHangulSyllable..kHangulSyllable + kSyllableCount).contains(&code_point) {
        let index = code_point - kHangulSyllable;
        vector::push(
            units,
            Unit {
                code_point: kLeadingJamo + index / kVowelAndTrailCount,
                combining_class: 0,
            },
        )?;
        vector::push(
            units,
            Unit {
                code_point: kVowelJamo + (index % kVowelAndTrailCount) / kTrailCount,
                combining_class: 0,
            },
        )?;
        let trail = index % kTrailCount;
        if trail != 0 {
            vector::push(
                units,
                Unit {
                    code_point: kTrailingJamo + trail,
                    combining_class: 0,
                },
            )?;
        }
        return Ok(());
    }
    if code_point >= 0x80 {
        let end = kDecompositions.len();
        let found = lower_bound(
            &kDecompositions,
            &u64::from(code_point),
            &|record, point| (record >> 42) < *point,
        );
        if found != end && (kDecompositions[found] >> 42) == u64::from(code_point) {
            let record = kDecompositions[found];
            Decompose(((record >> 21) & kCodePointMask) as u32, units)?;
            let second = (record & kCodePointMask) as u32;
            if second != 0 {
                Decompose(second, units)?;
            }
            return Ok(());
        }
    }
    vector::push(
        units,
        Unit {
            code_point,
            combining_class: CombiningClass(code_point),
        },
    )
}

fn Compose(first: u32, second: u32) -> u32 {
    if (kLeadingJamo..kLeadingJamo + kLeadCount).contains(&first)
        && (kVowelJamo..kVowelJamo + kVowelCount).contains(&second)
    {
        return kHangulSyllable
            + ((first - kLeadingJamo) * kVowelCount + second - kVowelJamo) * kTrailCount;
    }
    if (kHangulSyllable..kHangulSyllable + kSyllableCount).contains(&first)
        && (first - kHangulSyllable).is_multiple_of(kTrailCount)
        && second > kTrailingJamo
        && second < kTrailingJamo + kTrailCount
    {
        return first + second - kTrailingJamo;
    }
    let key = (u64::from(first) << 21) | u64::from(second);
    let end = kCompositions.len();
    let found = lower_bound(&kCompositions, &key, &|record, key| (record >> 21) < *key);
    if found != end && (kCompositions[found] >> 21) == key {
        (kCompositions[found] & kCodePointMask) as u32
    } else {
        0
    }
}

fn Reorder(units: &mut [Unit], scratch: &mut Vec<Unit>) -> Result<(), BadAlloc> {
    let mut positions = [0; 256];
    for unit in units.iter() {
        positions[unit.combining_class as usize] += 1;
    }
    let mut offset = 0;
    for count in &mut positions {
        let next = offset + *count;
        *count = offset;
        offset = next;
    }
    vector::resize(scratch, offset, Unit::default())?;
    for &unit in units.iter() {
        let position = &mut positions[unit.combining_class as usize];
        scratch[*position] = unit;
        *position += 1;
    }
    units.copy_from_slice(scratch);
    Ok(())
}

fn CanonicalOrder(units: &mut [Unit]) -> Result<(), BadAlloc> {
    let mut scratch = Vec::new();
    let mut start = 0;
    let mut previous = 0;
    let mut ordered = true;
    for i in 0..units.len() {
        let current = units[i].combining_class;
        if current == 0 {
            if !ordered {
                Reorder(&mut units[start..i], &mut scratch)?;
            }
            start = i + 1;
            ordered = true;
        } else if current < previous {
            ordered = false;
        }
        previous = current;
    }
    if !ordered {
        Reorder(&mut units[start..], &mut scratch)?;
    }
    Ok(())
}

fn CanonicalCompose(units: &mut Vec<Unit>) {
    let no_starter = units.len();
    let mut starter = no_starter;
    let mut out = 0;
    let mut previous = 0;
    for i in 0..units.len() {
        let unit = units[i];
        if starter != no_starter && (previous == 0 || previous < unit.combining_class) {
            let composed = Compose(units[starter].code_point, unit.code_point);
            if composed != 0 {
                units[starter].code_point = composed;
                continue;
            }
        }
        if unit.combining_class == 0 {
            starter = out;
        }
        units[out] = unit;
        out += 1;
        previous = unit.combining_class;
    }
    units.truncate(out);
}

pub fn Properties(code_point: u32) -> CharacterProperties {
    if code_point < 0x80 {
        return CharacterProperties::default();
    }
    const LOW_LIMIT: u32 = 0x80 + kLowProperties.len() as u32;
    if code_point < LOW_LIMIT {
        let info = kLowProperties[(code_point - 0x80) as usize];
        return CharacterProperties {
            combining_class: (info >> 8) as u8,
            flags: info as u8,
        };
    }
    let page = ((code_point >> 8) - (LOW_LIMIT >> 8)) as usize;
    if page + 1 >= kPageStarts.len() {
        return CharacterProperties::default();
    }
    let first = usize::from(kPageStarts[page]);
    let end = kProperties
        .len()
        .min(usize::from(kPageStarts[page + 1]) + 1);
    let range = first
        + lower_bound(&kProperties[first..end], &code_point, &|range, value| {
            range.last < *value
        });
    if range == end || code_point < kProperties[range].first {
        return CharacterProperties::default();
    }
    CharacterProperties {
        combining_class: kProperties[range].combining_class,
        flags: kProperties[range].flags,
    }
}

impl NfcCheck {
    pub fn append(
        &mut self,
        code_point: u32,
        properties: CharacterProperties,
    ) -> Result<bool, BadAlloc> {
        let current = properties.combining_class;
        if properties.nfc_no() || (current != 0 && current < self.last_class_) {
            return Ok(false);
        }
        if current == 0 && !properties.nfc_maybe() {
            if self.maybe_ && !self.normalized()? {
                return Ok(false);
            }
            self.starter_ = code_point;
            self.starter_decomposes_ = properties.decomposes();
            self.following_.clear();
            self.maybe_ = false;
        } else if self.starter_decomposes_ {
            vector::push(&mut self.following_, (code_point << 8) | u32::from(current))?;
            self.maybe_ |= properties.nfc_maybe();
        } else {
            if properties.nfc_maybe()
                && self.starter_ != Self::NoStarter
                && (self.last_class_ == 0 || self.last_class_ < current)
                && Compose(self.starter_, code_point) != 0
            {
                return Ok(false);
            }
            if current == 0 {
                self.starter_ = code_point;
            }
        }
        self.last_class_ = current;
        Ok(true)
    }

    pub fn normalized(&self) -> Result<bool, BadAlloc> {
        if !self.maybe_ {
            return Ok(true);
        }
        let mut units = Vec::new();
        vector::reserve(&mut units, self.following_.len() + 1)?;
        Decompose(self.starter_, &mut units)?;
        for &mark in &self.following_ {
            vector::push(
                &mut units,
                Unit {
                    code_point: mark >> 8,
                    combining_class: mark as u8,
                },
            )?;
        }
        CanonicalOrder(&mut units)?;
        CanonicalCompose(&mut units);
        if units.len() != self.following_.len() + 1 || units[0].code_point != self.starter_ {
            return Ok(false);
        }
        Ok(self
            .following_
            .iter()
            .zip(&units[1..])
            .all(|(&mark, unit)| (mark >> 8) == unit.code_point))
    }
}
