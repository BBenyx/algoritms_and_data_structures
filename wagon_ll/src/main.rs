#[derive(Debug, Clone, PartialEq, Eq)]
struct WagonInfo {
    id: u32,
    load_kg: u32,
}

#[derive(Debug)]
struct Node {
    wagon: WagonInfo,
    next: Option<Box<Node>>,
}

#[derive(Debug)]
struct Train {
    head: Option<Box<Node>>,
    len: usize,
}

impl Train {
    fn new() -> Self {
        Self { head: None, len: 0 }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn contains(&self, id: u32) -> bool {
        // TODO: traverse the list.
        todo!()
    }

    fn push_front(&mut self, wagon: WagonInfo) -> bool {
        // TODO: reject duplicate IDs and attach a new node at the head.
        todo!()
    }

    fn push_back(&mut self, wagon: WagonInfo) -> bool {
        // TODO: reject duplicate IDs and walk to the final `next` link.
        todo!()
    }

    fn insert_after(&mut self, existing_id: u32, wagon: WagonInfo) -> bool {
        // TODO: find the target node and splice the new node after it.
        todo!()
    }

    fn remove(&mut self, id: u32) -> Option<WagonInfo> {
        // TODO: unlink the matching node without losing the rest of the list.
        todo!()
    }

    fn reverse(&mut self) {
        // TODO: reverse the links in one pass using prev/current/next links.
        todo!()
    }

    fn total_load(&self) -> u64 {
        // TODO: sum all loads. Use u64 for the total.
        todo!()
    }

    fn to_vec(&self) -> Vec<WagonInfo> {
        // TODO: clone the wagon information in list order for display.
        todo!()
    }
}

fn main() {
    let mut train = Train::new();
    train.push_back(WagonInfo { id: 20, load_kg: 8_000 });
    train.push_front(WagonInfo { id: 10, load_kg: 6_000 });
    train.push_back(WagonInfo { id: 40, load_kg: 7_500 });
    train.insert_after(20, WagonInfo { id: 30, load_kg: 9_000 });

    println!("before: {:?}", train.to_vec());
    println!("removed: {:?}", train.remove(20));
    train.reverse();
    println!("after:  {:?}", train.to_vec());
    println!("wagons: {}, total load: {} kg", train.len(), train.total_load());
}