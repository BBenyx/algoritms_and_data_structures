use std::collections::HashMap;
use std::thread::current;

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

impl Node {
    fn new(wagon: WagonInfo) -> Self {
        Self {
            wagon,
            next: None,
        }
    }

    fn new_with_next(wagon: WagonInfo, next: Option<Box<Node>>) -> Self {
        Self {
            wagon,
            next,
        }
    }
}

#[derive(Debug)]
struct Train {
    head: Option<Box<Node>>,
    id_set: HashMap<u32, ()>,
    len: usize,
}

impl Train {
    fn new() -> Self {
        Self {
            head: None,
            id_set: HashMap::new(),
            len: 0
        }
    }

    fn len(&self) -> usize {
        self.len
    }

    fn is_empty(&self) -> bool {
        self.len == 0
    }

    fn contains(&self, id: u32) -> bool {
        if let Some(_) = self.id_set.get(&id) {
            return true;
        }
        false
    }

    fn push_front(&mut self, wagon: WagonInfo) -> bool {
        if self.id_set.get(&wagon.id).is_some() {
            return false;
        } else {
            self.id_set.insert(wagon.id, ());
        }

        let next = self.head.take();
        self.head = Some(Box::new(Node::new_with_next(wagon, next)));
        self.len += 1;
        true
    }

    fn push_back(&mut self, wagon: WagonInfo) -> bool {
        if self.id_set.get(&wagon.id).is_some() {
            return false;
        } else {
            self.id_set.insert(wagon.id, ());
        }
        let mut current = &mut self.head;

        while let Some(node) = current {
            current = &mut node.next;
        }
        *current = Some(Box::new(Node::new(wagon)));
        self.len += 1;
        true
    }

    fn insert_after(&mut self, existing_id: u32, wagon: WagonInfo) -> bool {
        if self.id_set.get(&wagon.id).is_some() || self.id_set.get(&wagon.id).is_none() {
            return false;
        } else {
            self.id_set.insert(wagon.id, ());
        }

        let mut current = &mut self.head;
        while let Some(node) = current {
            if node.wagon.id == existing_id {
                let next = node.next.take();
                node.next = Some(Box::new(Node::new_with_next(wagon, next)));
                break;
            }
            current = &mut node.next;
        }
        self.len += 1;
        true
    }

    fn remove(&mut self, id: u32) -> Option<WagonInfo> {
        if self.id_set.get(&id).is_none() {
            return None;
        } else {
            self.id_set.remove(&id);
        }
        let mut current = &mut self.head;
        while let Some(node) = current {
            
            if let Some(next) = &mut node.next
                && next.wagon.id == id
                && let Some(mut tmp_node) = node.next.take() {
                
                let removed_next = tmp_node.next.take();
                node.next = removed_next;
                
                return Some(tmp_node.wagon)
            };
            current = &mut node.next;
        }
        None
    }

    fn reverse(&mut self) {
        let mut current = match &mut self.head {
            Some(ptr) => ptr.next.take(),
            None => return,
        };
        let mut prev = self.head.take();
        let mut next = match &mut current {
            Some(ptr) => ptr.next.take(),
            None => None,
        };

        while next.is_some() {
            current.as_mut().unwrap().next = prev;
            prev = current;
            current = next;
            next = current.as_mut().unwrap().next.take();
        }
        current.as_mut().unwrap().next = prev;
        self.head = current;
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