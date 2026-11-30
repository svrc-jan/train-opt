pub struct Arena<T> {
    off: Vec<usize>,
    data: Vec<T>,
}

impl<T> Arena<T> {
    pub fn new() -> Self {
        Self {
            off: vec![0],
            data: Vec::new(),
        }
    }

    #[inline(always)]
    pub fn push(&mut self, value: T) {
        self.data.push(value);
    }

    #[inline(always)]
    pub fn push_chunk(&mut self, values: &[T])
    where 
        T: Clone
    {
        self.data.extend_from_slice(values);
        self.close_chunk();
    }

    #[inline(always)]
    pub fn close_chunk(&mut self) {
        self.off.push(self.data.len());
    }

    #[inline(always)]
    pub fn chunk(&self, index: usize) -> &[T] {
        let start = self.off[index];
        let end = self.off[index + 1];
        &self.data[start..end]
    }

    #[inline(always)]
    pub fn len(&self) -> usize {
        self.off.len() - 1
    }
}
