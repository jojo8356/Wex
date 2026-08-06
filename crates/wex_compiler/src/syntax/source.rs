#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Stable identifier for a source file.
pub struct SourceId(pub u32);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// Byte span inside a source file.
pub struct SourceSpan {
    /// Source file id.
    pub source_id: SourceId,
    /// Inclusive start byte offset.
    pub start: usize,
    /// Exclusive end byte offset.
    pub end: usize,
}

// Constructors for source spans.
impl SourceSpan {
    /// Creates a source span from a source id and byte range.
    pub fn new(source_id: SourceId, start: usize, end: usize) -> Self {
        Self {
            source_id,
            start,
            end,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
/// One-based line and column position.
pub struct LineColumn {
    /// One-based line number.
    pub line: usize,
    /// One-based column number.
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Source file text and metadata used by lexer and parser.
pub struct SourceFile {
    // Stable source id.
    id: SourceId,
    // User-facing source path.
    path: String,
    // Source text.
    text: String,
}

// Source file accessors and position helpers.
impl SourceFile {
    /// Creates a source file with default source id zero.
    pub fn new(path: impl Into<String>, text: impl Into<String>) -> Self {
        Self {
            id: SourceId(0),
            path: path.into(),
            text: text.into(),
        }
    }

    /// Returns this source file id.
    pub fn id(&self) -> SourceId {
        self.id
    }

    /// Returns the source path.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// Returns the source text.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Converts a byte offset to a one-based line and column.
    pub fn line_column(&self, byte_offset: usize) -> Option<LineColumn> {
        if byte_offset > self.text.len() || !self.text.is_char_boundary(byte_offset) {
            return None;
        }

        let mut line = 1;
        let mut line_start = 0;

        for (idx, ch) in self.text.char_indices() {
            if idx >= byte_offset {
                break;
            }

            if ch == '\n' {
                line += 1;
                line_start = idx + ch.len_utf8();
            }
        }

        Some(LineColumn {
            line,
            column: byte_offset - line_start + 1,
        })
    }
}
