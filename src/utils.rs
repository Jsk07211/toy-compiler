//! various utilities useful across the crate.

// SECTION: JSON

/// serialize an object into JSON.
pub fn as_json<T: serde::Serialize>(obj: &T) -> String {
    serde_json::to_string(obj).expect("should be serializable to json")
}

// SECTION: tracking validity

/// tracks the validity of a data structure; can be Unvalidated or Validated.
/// use as a phantom type in the data structure being tracked.
pub trait Validity {}

#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[allow(missing_docs)]
pub struct Unvalidated;

#[derive(
    Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
#[allow(missing_docs)]
pub struct Validated;

impl Validity for Unvalidated {}
impl Validity for Validated {}
