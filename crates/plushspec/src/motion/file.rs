use super::number::{metres, radius, share, size};
use super::{STILL, SoftFrame, SoftLate, SoftMark, SoftMotion, SoftPlace};
use crate::error::PlushSpecError;
use serde::de::value::MapAccessDeserializer;
use serde::de::{Error as _, MapAccess, Visitor};
use serde::ser::Error as _;
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::marker::PhantomData;

#[derive(Serialize, Deserialize)]
#[serde(remote = "SoftMotion", deny_unknown_fields)]
struct Motion {
    schema_version: u32,
    id: String,
    #[serde(deserialize_with = "size")]
    seconds: f32,
    #[serde(deserialize_with = "size")]
    grain: f32,
    #[serde(serialize_with = "list", deserialize_with = "objects")]
    frames: Vec<SoftFrame>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SoftFrame", deny_unknown_fields)]
struct Frame {
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "list",
        deserialize_with = "objects"
    )]
    moved: Vec<SoftPlace>,
    #[serde(
        default,
        skip_serializing_if = "SoftLate::is_still",
        serialize_with = "Told::write",
        deserialize_with = "object"
    )]
    late: SoftLate,
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        serialize_with = "list",
        deserialize_with = "objects"
    )]
    marks: Vec<SoftMark>,
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SoftPlace", deny_unknown_fields)]
struct Place {
    on: [i32; 3],
    #[serde(deserialize_with = "metres")]
    by: [f32; 3],
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SoftLate", deny_unknown_fields)]
struct Late {
    #[serde(default = "still")]
    ear_l: [f32; 4],
    #[serde(default = "still")]
    ear_r: [f32; 4],
    #[serde(default = "still")]
    tail: [f32; 4],
}

#[derive(Serialize, Deserialize)]
#[serde(remote = "SoftMark", deny_unknown_fields)]
struct Mark {
    #[serde(deserialize_with = "metres")]
    at: [f32; 3],
    #[serde(deserialize_with = "radius")]
    radius: f32,
    #[serde(default, deserialize_with = "share")]
    pressed: f32,
    #[serde(default, deserialize_with = "share")]
    wet: f32,
}

fn still() -> [f32; 4] {
    STILL
}

pub(super) trait Told: Sized {
    fn read<'de, D: Deserializer<'de>>(from: D) -> Result<Self, D::Error>;
    fn write<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error>;
}

macro_rules! told {
    ($($own:ident as $told:ident, $why:ty;)*) => {$(
        impl Told for $own {
            fn read<'de, D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                $told::deserialize(from)
            }

            fn write<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                $told::serialize(self, to)
            }
        }

        impl<'de> Deserialize<'de> for $own {
            fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
                let own: Self = object(from)?;
                let sound: Result<(), $why> = own.sound();
                sound.map_err(D::Error::custom)?;
                Ok(own)
            }
        }

        impl Serialize for $own {
            fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
                let sound: Result<(), $why> = self.sound();
                sound.map_err(S::Error::custom)?;
                self.write(to)
            }
        }
    )*};
}

told! {
    SoftMotion as Motion, PlushSpecError;
    SoftFrame as Frame, &'static str;
    SoftPlace as Place, &'static str;
    SoftLate as Late, &'static str;
    SoftMark as Mark, &'static str;
}

pub(super) struct Object<T>(pub(super) T);

struct Keys<T>(PhantomData<T>);

impl<'de, T: Told> Visitor<'de> for Keys<T> {
    type Value = Object<T>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Self::Value, A::Error> {
        T::read(MapAccessDeserializer::new(map)).map(Object)
    }
}

impl<'de, T: Told> Deserialize<'de> for Object<T> {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Self, D::Error> {
        from.deserialize_map(Keys(PhantomData))
    }
}

impl<T: Told> Serialize for Object<&T> {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        self.0.write(to)
    }
}

fn object<'de, T: Told, D: Deserializer<'de>>(from: D) -> Result<T, D::Error> {
    Object::deserialize(from).map(|Object(own)| own)
}

fn objects<'de, T: Told, D: Deserializer<'de>>(from: D) -> Result<Vec<T>, D::Error> {
    let all = Vec::deserialize(from)?;
    Ok(all.into_iter().map(|Object(own)| own).collect())
}

fn list<T: Told, S: Serializer>(all: &[T], to: S) -> Result<S::Ok, S::Error> {
    to.collect_seq(all.iter().map(Object))
}
