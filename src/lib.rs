//! A pixel-art language: documents, pictures, and the frames they paint.

#![warn(missing_docs)]
#![forbid(unsafe_code)]

mod frame;
mod name;

pub use frame::{Frame, Rgba};
pub use name::{ClassName, ItemName};
