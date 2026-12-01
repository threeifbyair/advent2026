use std::fmt::{self, Write};

// 1. A reusable wrapper that indents every line of `T`
pub struct Indented<'a, T: ?Sized> {
    inner: &'a T,
    spaces: usize,
}

impl<T: fmt::Display + ?Sized> fmt::Display for Indented<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // An adapter writer that injects spaces at the start of every line
        struct PadWriter<'a, 'b> {
            f: &'a mut fmt::Formatter<'b>,
            spaces: usize,
            at_line_start: bool,
        }

        impl fmt::Write for PadWriter<'_, '_> {
            fn write_str(&mut self, s: &str) -> fmt::Result {
                for line in s.split_inclusive('\n') {
                    if self.at_line_start && !line.is_empty() {
                        // Write `self.spaces` spaces with zero allocations
                        write!(self.f, "{:width$}", "", width = self.spaces)?;
                    }
                    self.f.write_str(line)?;
                    self.at_line_start = line.ends_with('\n');
                }
                Ok(())
            }
        }

        let mut writer = PadWriter {
            f,
            spaces: self.spaces,
            at_line_start: true,
        };
        write!(writer, "{}", self.inner)
    }
}

// 2. Optional extension trait so ANY `Display` type gets `.indented(n)`
pub trait IndentExt: fmt::Display {
    fn indented(&self, spaces: usize) -> Indented<'_, Self> {
        Indented {
            inner: self,
            spaces,
        }
    }
}

impl<T: fmt::Display + ?Sized> IndentExt for T {}
