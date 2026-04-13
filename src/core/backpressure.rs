//! Output buffer with backpressure management.

/// Strategy when the buffer is full.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackpressureStrategy {
    Drop,
    Wait,
    Coalesce,
}

/// Options for the output buffer.
#[derive(Debug, Clone)]
pub struct BackpressureOptions {
    pub high_water_mark: usize,
    pub strategy: BackpressureStrategy,
}

impl Default for BackpressureOptions {
    fn default() -> Self {
        Self {
            high_water_mark: 64 * 1024,
            strategy: BackpressureStrategy::Wait,
        }
    }
}

/// Output buffer that handles backpressure when writing to terminal.
///
/// When `write()` returns `false`, data is queued internally and flushed
/// once `drain()` is called. This mirrors Node.js's backpressure model.
pub struct OutputBuffer {
    pending: Vec<String>,
    draining: bool,
    high_water_mark: usize,
    strategy: BackpressureStrategy,
    buffered_size: usize,
    written: Vec<u8>,
}

impl OutputBuffer {
    pub fn new(options: BackpressureOptions) -> Self {
        Self {
            pending: Vec::new(),
            draining: false,
            high_water_mark: options.high_water_mark,
            strategy: options.strategy,
            buffered_size: 0,
            written: Vec::new(),
        }
    }

    pub fn write(&mut self, data: &str) -> bool {
        if self.draining || !self.pending.is_empty() {
            return self.enqueue(data);
        }

        self.written.extend(data.as_bytes());
        true
    }

    pub fn flush(&mut self) {
        while let Some(chunk) = self.pending.first() {
            self.written.extend(chunk.as_bytes());
            self.buffered_size = self.buffered_size.saturating_sub(chunk.len());
            self.pending.remove(0);
        }
        self.draining = false;
        self.buffered_size = 0;
    }

    pub fn drain(&mut self) {
        self.flush();
    }

    pub fn buffered_size(&self) -> usize {
        self.buffered_size
    }

    pub fn is_ready(&self) -> bool {
        !self.draining && self.pending.is_empty()
    }

    pub fn take_written(&mut self) -> Vec<u8> {
        let out = self.written.clone();
        self.written.clear();
        out
    }

    pub fn take_written_string(&mut self) -> String {
        let out = String::from_utf8_lossy(&self.written).to_string();
        self.written.clear();
        out
    }

    fn enqueue(&mut self, data: &str) -> bool {
        let data_size = data.len();

        if self.buffered_size + data_size > self.high_water_mark {
            match self.strategy {
                BackpressureStrategy::Drop => return false,
                BackpressureStrategy::Coalesce => {
                    self.pending.clear();
                    self.pending.push(data.to_string());
                    self.buffered_size = data_size;
                    return false;
                }
                BackpressureStrategy::Wait => {}
            }
        }

        self.pending.push(data.to_string());
        self.buffered_size += data_size;
        self.draining = true;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_output_buffer_write() {
        let mut buf = OutputBuffer::new(BackpressureOptions::default());
        assert!(buf.write("hello"));
        assert_eq!(buf.take_written_string(), "hello");
    }

    #[test]
    fn test_output_buffer_backpressure_wait() {
        let mut buf = OutputBuffer::new(BackpressureOptions {
            high_water_mark: 10,
            strategy: BackpressureStrategy::Wait,
        });
        assert!(buf.write("0123456789"));
        assert!(buf.write("overflow"));
        buf.drain();
        assert!(buf.is_ready());
    }

    #[test]
    fn test_output_buffer_backpressure_drop() {
        let mut buf = OutputBuffer::new(BackpressureOptions {
            high_water_mark: 10,
            strategy: BackpressureStrategy::Drop,
        });
        assert!(buf.write("0123456789"));
        assert!(buf.write("overflow"));
    }

    #[test]
    fn test_output_buffer_backpressure_coalesce() {
        let mut buf = OutputBuffer::new(BackpressureOptions {
            high_water_mark: 10,
            strategy: BackpressureStrategy::Coalesce,
        });
        assert!(buf.write("0123456789"));
        assert!(buf.write("new"));
        buf.drain();
        let out = buf.take_written_string();
        assert!(out.contains("new"));
    }
}
