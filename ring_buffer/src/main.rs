use std::fmt::Debug;

#[derive(Debug)]
struct RingBuffer {
    head: *mut i64,
    oldest_idx: usize,
    cap: usize,
    len: usize,
}

impl RingBuffer {
    fn new(initial_capacity: usize) -> Self {
        let capacity = initial_capacity.max(1);
        Self {
            head: alloc_i64(initial_capacity),
            oldest_idx: 0,
            cap: initial_capacity,
            len: 0,
        }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn capacity(&self) -> usize {
        self.cap
    }

    fn grow(&mut self) {
        let new_array = alloc_i64(self.cap * 2);
        for i in self.oldest_idx..self.oldest_idx + self.len {
            unsafe {
                *new_array.add(i - self.oldest_idx) = *self.head.add(i % self.cap);
            }
        }
        self.oldest_idx = 0;
        self.cap = self.cap * 2;
        self.head = new_array;
    }

    fn push_back(&mut self, value: i64) {
        if self.cap == self.len {
            self.grow();
        }
        unsafe {
            *self.head.add((self.oldest_idx + self.len) % self.cap) = value;
        }
        self.len += 1;
    }

    fn pop_front(&mut self) -> Option<i64> {
        if self.len == 0 {
            return None;
        }
        let old_idx = self.oldest_idx;
        self.oldest_idx = (self.oldest_idx + 1) % self.cap;
        self.len -= 1;
        unsafe {
            Some(*self.head.add(old_idx))
        }
    }

    fn get(&self, logical_index: usize) -> Option<i64> {
        if logical_index >= self.len {
            return None;
        }
        unsafe {
            Some(*self.head.add((self.oldest_idx + logical_index) % self.cap))
        }
    }

    fn to_vec(&self) -> Vec<i64> {
        let mut vec = Vec::new();
        for i in self.oldest_idx..self.oldest_idx + self.len {
            unsafe {
                vec.push(*self.head.add(i % self.cap));
            }
        }
        vec
    }
}

impl Drop for RingBuffer {
    fn drop(&mut self) {
        dealloc_i64(self.head, self.cap);
    }
}

fn main() {
    let mut readings = RingBuffer::new(3);

    readings.push_back(10);
    readings.push_back(20);
    readings.push_back(30);
    println!("{} / {}: {:?}", readings.len(), readings.capacity(), readings.to_vec());

    println!("removed: {:?}", readings.pop_front());
    readings.push_back(40);
    readings.push_back(50); // wraps and then forces a resize
    readings.push_back(60);

    println!("{} / {}: {:?}", readings.len(), readings.capacity(), readings.to_vec());
    println!("oldest: {:?}, newest: {:?}", readings.get(0), readings.get(readings.len() - 1));
}


fn alloc_i64(size: usize) -> *mut i64 {
    let layout = std::alloc::Layout::array::<i64>(size).unwrap();
    unsafe { std::alloc::alloc(layout) as *mut i64 }
}
fn dealloc_i64(ptr: *mut i64, size: usize) {
    let layout = std::alloc::Layout::array::<i64>(size).unwrap();
    unsafe { std::alloc::dealloc(ptr as *mut u8, layout); }
}