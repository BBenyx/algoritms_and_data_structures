#[derive(Debug)]
struct RingBuffer {
    // Suggested representation: slots, head, and len.
    // `head` is the physical index of the oldest logical element.
    slots: Vec<Option<i64>>,
    head: usize,
    len: usize,
}

impl RingBuffer {
    fn new(initial_capacity: usize) -> Self {
        let capacity = initial_capacity.max(1);
        Self {
            slots: vec![None; capacity],
            head: 0,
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
        self.slots.len()
    }

    fn grow(&mut self) {
        // TODO: allocate a larger array and copy the logical sequence so that
        // the oldest element is stored at index 0 afterwards.
        todo!()
    }

    fn push_back(&mut self, value: i64) {
        // TODO: grow if full, then insert at the logical tail.
        todo!()
    }

    fn pop_front(&mut self) -> Option<i64> {
        // TODO: remove the oldest element and advance the head circularly.
        todo!()
    }

    fn get(&self, logical_index: usize) -> Option<i64> {
        // TODO: translate a logical index into a physical index.
        todo!()
    }

    fn to_vec(&self) -> Vec<i64> {
        // TODO: return the logical contents from oldest to newest.
        todo!()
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