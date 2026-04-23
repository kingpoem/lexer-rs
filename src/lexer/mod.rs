#[path = "lexer.rs"]
mod scan;
pub mod token;

#[cfg(test)]
mod test_lexer;

pub use scan::Lexer;
