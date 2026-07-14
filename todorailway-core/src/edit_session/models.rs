mod draft;
mod template;
mod validated;
pub use draft::*;
pub use template::*;
pub use validated::*;

#[cfg(test)]
mod _test_convertion;
