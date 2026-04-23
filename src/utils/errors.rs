use std::fmt;
use std::path::PathBuf;

#[derive(Debug)]
pub enum LexerError {
    InvalidTokenExtension,
    InvalidOutputFilename,
    ReadInput {
        path: PathBuf,
        source: std::io::Error,
    },
    CreateOutputDir {
        path: PathBuf,
        source: std::io::Error,
    },
    WriteOutput {
        path: PathBuf,
        source: std::io::Error,
    },
    /// 词法扫描错误（行列为 1-based）
    Tokenize {
        line: usize,
        column: usize,
        message: String,
    },
}

impl fmt::Display for LexerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LexerError::InvalidTokenExtension => {
                write!(f, "输出文件名必须以 .token 结尾")
            }
            LexerError::InvalidOutputFilename => write!(f, "输出文件名无效"),
            LexerError::ReadInput { path, source } => {
                write!(f, "读取输入文件失败: {} ({source})", path.display())
            }
            LexerError::CreateOutputDir { path, source } => {
                write!(f, "创建输出目录失败: {} ({source})", path.display())
            }
            LexerError::WriteOutput { path, source } => {
                write!(f, "写入输出文件失败: {} ({source})", path.display())
            }
            LexerError::Tokenize {
                line,
                column,
                message,
            } => {
                write!(f, "词法错误: {line}:{column} {message}")
            }
        }
    }
}

impl std::error::Error for LexerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            LexerError::ReadInput { source, .. }
            | LexerError::CreateOutputDir { source, .. }
            | LexerError::WriteOutput { source, .. } => Some(source),
            _ => None,
        }
    }
}
