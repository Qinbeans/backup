//! Whatever is in a raid as bits: only what differs from what the other side has already.

use super::bits::{Reader, Writer};
use crate::utils::vec3::Vec3;

/// What is an even number of these parts of a metre takes only a few bits, see [`rounded`].
const PARTS: f32 = 256.0;

/// Something that can be sent. `before` is what the other side has in its place, if there is anything.
///
/// For structs and enums [`wire!`](crate::wire::wire) writes both, beside where they are, so that
/// nobody can add to one of them and forget this.
pub(crate) trait Wire: Copy + PartialEq {
    fn write(&self, before: Option<&Self>, to: &mut Writer);
    fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self>;
}

/// Write something, or only a bit if it is the same as before.
pub(crate) fn put<T: Wire>(it: &T, before: Option<&T>, to: &mut Writer) {
    let differs = before != Some(it);
    if before.is_some() {
        to.bit(differs);
    }
    if differs {
        it.write(before, to);
    }
}

pub(crate) fn take<T: Wire>(before: Option<&T>, from: &mut Reader) -> Option<T> {
    match before {
        Some(before) if !from.bit()? => Some(*before),
        _ => T::read(before, from),
    }
}

/// How the fields of a struct, or the kinds of an enum, are written and read. Those of a struct after
/// `but` are not sent, and are as they usually are on the other side.
macro_rules! wire {
    (struct $name:ident { $($field:ident),* $(,)? } $(but { $($left:ident),* })?) => {
        impl $crate::wire::Wire for $name {
            fn write(&self, before: Option<&Self>, to: &mut $crate::wire::Writer) {
                let Self { $($field,)* $($($left: _,)*)? } = self;
                $($crate::wire::put($field, before.map(|before| &before.$field), to);)*
            }

            fn read(before: Option<&Self>, from: &mut $crate::wire::Reader) -> Option<Self> {
                Some(Self {
                    $($field: $crate::wire::take(before.map(|before| &before.$field), from)?,)*
                    $($($left: Default::default(),)*)?
                })
            }
        }
    };
    // Without anything before it, for whoever has more to say about that.
    (parts of $name:ident { $($field:ident),* $(,)? }) => {
        impl $name {
            fn write_parts(&self, to: &mut $crate::wire::Writer) {
                let Self { $($field),* } = self;
                $($crate::wire::put($field, None, to);)*
            }

            fn read_parts(from: &mut $crate::wire::Reader) -> Option<Self> {
                Some(Self { $($field: $crate::wire::take(None, from)?),* })
            }
        }
    };
    // With only one thing in it, which has no name.
    (struct $name:ident(one)) => {
        impl $crate::wire::Wire for $name {
            fn write(&self, before: Option<&Self>, to: &mut $crate::wire::Writer) {
                self.0.write(before.map(|before| &before.0), to);
            }

            fn read(before: Option<&Self>, from: &mut $crate::wire::Reader) -> Option<Self> {
                let one = $crate::wire::Wire::read(before.map(|before| &before.0), from)?;
                Some(Self(one))
            }
        }
    };
    (enum $name:ident {
        $($kind:ident $({ $($field:ident),* })? $(( $($part:ident),* ))?),* $(,)?
    }) => {
        impl $crate::wire::Wire for $name {
            fn write(&self, _: Option<&Self>, to: &mut $crate::wire::Writer) {
                enum Number { $($kind),* }
                match self {
                    $(Self::$kind $({ $($field),* })? $(( $($part),* ))? => {
                        to.number(Number::$kind as u64);
                        $($($crate::wire::put($field, None, to);)*)?
                        $($($crate::wire::put($part, None, to);)*)?
                    })*
                }
            }

            fn read(_: Option<&Self>, from: &mut $crate::wire::Reader) -> Option<Self> {
                let number = from.number()?;
                let mut kinds = 0..;
                $(if kinds.next() == Some(number) {
                    $($(let $field = $crate::wire::take(None, from)?;)*)?
                    $($(let $part = $crate::wire::take(None, from)?;)*)?
                    return Some(Self::$kind $({ $($field),* })? $(( $($part),* ))?);
                })*
                None
            }
        }
    };
}
pub(crate) use wire;

/// Whole numbers as how far they are from the one before, around the end if that is shorter.
macro_rules! whole {
    ($($type:ty as $signed:ty),*) => {$(
        impl Wire for $type {
            fn write(&self, before: Option<&Self>, to: &mut Writer) {
                let away = self.wrapping_sub(before.copied().unwrap_or(0)) as $signed;
                let folded = (away << 1) ^ (away >> (<$signed>::BITS - 1));
                to.number((folded as $type).into());
            }

            fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
                let folded = <$type>::try_from(from.number()?).ok()?;
                let away = (folded >> 1) ^ (folded & 1).wrapping_neg();
                Some(before.copied().unwrap_or(0).wrapping_add(away))
            }
        }
    )*};
}
whole!(u8 as i8, u16 as i16, u32 as i32, u64 as i64);

/// Those with a sign like those without one.
macro_rules! signed {
    ($($type:ty as $plain:ty),*) => {$(
        impl Wire for $type {
            fn write(&self, before: Option<&Self>, to: &mut Writer) {
                let before = before.map(|before| *before as $plain);
                (*self as $plain).write(before.as_ref(), to);
            }

            fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
                let before = before.map(|before| *before as $plain);
                Some(<$plain>::read(before.as_ref(), from)? as $type)
            }
        }
    )*};
}
signed!(i8 as u8, i32 as u32);

impl Wire for bool {
    fn write(&self, _: Option<&Self>, to: &mut Writer) {
        to.bit(*self);
    }

    fn read(_: Option<&Self>, from: &mut Reader) -> Option<Self> {
        from.bit()
    }
}

/// To the nearest part of a metre that takes only a few bits. It is never more than two millimetres
/// away.
pub(crate) fn rounded(metres: f32) -> f32 {
    // Adding 0 turns -0 into 0.
    (metres * PARTS).round() / PARTS + 0.0
}

/// In how many of those parts it is, if that is all there is to it.
fn parts(metres: f32) -> Option<i32> {
    let parts = (metres * PARTS) as i32;
    let is_all = (parts as f32 / PARTS).to_bits() == metres.to_bits();
    is_all.then_some(parts)
}

impl Wire for f32 {
    fn write(&self, before: Option<&Self>, to: &mut Writer) {
        let even = parts(*self);
        to.bit(even.is_some());
        match even {
            Some(even) => even.write(before.copied().and_then(parts).as_ref(), to),
            None => to.bits(self.to_bits(), u32::BITS),
        }
    }

    fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
        if from.bit()? {
            let even = i32::read(before.copied().and_then(parts).as_ref(), from)?;
            return Some(even as f32 / PARTS);
        }
        // Nothing in a raid is without an end, or no number at all.
        let it = f32::from_bits(from.bits(u32::BITS)?);
        it.is_finite().then_some(it)
    }
}

impl Wire for Vec3 {
    fn write(&self, before: Option<&Self>, to: &mut Writer) {
        let numbers = |v: &Self| [v.x, v.y, v.z];
        numbers(self).write(before.map(numbers).as_ref(), to);
    }

    fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
        let before = before.map(|v| [v.x, v.y, v.z]);
        let [x, y, z] = <[f32; 3]>::read(before.as_ref(), from)?;
        Some(Self::new(x, y, z))
    }
}

impl<T: Wire> Wire for Option<T> {
    fn write(&self, before: Option<&Self>, to: &mut Writer) {
        to.bit(self.is_some());
        if let Some(it) = self {
            put(it, before.and_then(Option::as_ref), to);
        }
    }

    fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
        Some(match from.bit()? {
            true => Some(take(before.and_then(Option::as_ref), from)?),
            false => None,
        })
    }
}

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn write(&self, before: Option<&Self>, to: &mut Writer) {
        for (i, it) in self.iter().enumerate() {
            put(it, before.map(|before| &before[i]), to);
        }
    }

    fn read(before: Option<&Self>, from: &mut Reader) -> Option<Self> {
        let first = take(before.and_then(|before| before.first()), from)?;
        let mut all = [first; N];
        for (i, place) in all.iter_mut().enumerate().skip(1) {
            *place = take(before.map(|before| &before[i]), from)?;
        }
        Some(all)
    }
}
