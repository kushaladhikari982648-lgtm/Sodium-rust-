//! Reusable allocations for meshes, vertex buffers, and other short-lived render objects.

pub struct ObjectPool<T, F> {
    free: Vec<T>,
    factory: F,
    capacity: usize,
    high_water: usize,
}

impl<T, F> ObjectPool<T, F>
where
    F: Fn() -> T,
{
    pub fn with_factory(factory: F) -> Self {
        Self::with_capacity(64, factory)
    }

    pub fn with_capacity(capacity: usize, factory: F) -> Self {
        Self { free: Vec::with_capacity(capacity), factory, capacity, high_water: 0 }
    }

    pub fn acquire(&mut self) -> T {
        let value = self.free.pop().unwrap_or_else(|| (self.factory)());
        self.high_water = self.high_water.max(self.free.len() + 1);
        value
    }

    pub fn release(&mut self, value: T) {
        if self.free.len() < self.capacity {
            self.free.push(value);
        }
    }

    pub fn len(&self) -> usize {
        self.free.len()
    }

    pub fn is_empty(&self) -> bool {
        self.free.is_empty()
    }

    pub fn clear(&mut self) {
        self.free.clear();
    }

    pub fn high_water(&self) -> usize {
        self.high_water
    }
}

impl<T: Default> ObjectPool<T, fn() -> T> {
    pub fn new() -> Self {
        Self::with_factory(default_factory::<T>)
    }
}

fn default_factory<T: Default>() -> T {
    T::default()
}

impl<T: Default> Default for ObjectPool<T, fn() -> T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn released_objects_are_reused() {
        let mut pool = ObjectPool::with_capacity(2, Vec::<u8>::new);
        let mut value = pool.acquire();
        value.push(7);
        pool.release(value);
        let reused = pool.acquire();
        assert_eq!(reused, vec![7]);
        assert_eq!(pool.high_water(), 1);
    }

    #[test]
    fn pool_capacity_is_bounded() {
        let mut pool = ObjectPool::with_capacity(1, Vec::<u8>::new);
        pool.release(vec![1]);
        pool.release(vec![2]);
        assert_eq!(pool.len(), 1);
    }
}
