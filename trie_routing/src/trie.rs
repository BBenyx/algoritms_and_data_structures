use crate::interface::Interface;
use crate::parse;
use std::rc::Rc;

struct Node {
    interface: Option<Rc<Interface>>,
    zero: Option<Box<Node>>,
    one: Option<Box<Node>>,
}

impl Node {
    fn new() -> Self {
        Self {
            interface: None,
            zero: None,
            one: None,
        }
    }
}

pub struct RoutingTrie {
    head: Box<Node>,
}

impl RoutingTrie {
    pub fn new() -> Self {
        Self {
            head: Box::new(Node::new()),
        }
    }

    pub fn add_route(&mut self, ip: &str, submask: u8, interface: Rc<Interface>) {
        let network_id = parse::parse_ip(ip, submask);
        Self::dps_add(&mut self.head, &network_id, interface);
    }

    pub fn remove_route(&mut self, ip: &str, submask: u8) -> Option<Rc<Interface>> {
        let network_id = parse::parse_ip(ip, submask);
        Self::dps_del(&mut self.head, &network_id)
    }

    pub fn ip_match(&mut self, ip: &str, submask: u8) -> Option<Rc<Interface>> {
        let network_id = parse::parse_ip(ip, submask);
        Self::dps_matches(&mut self.head, &network_id)
    }

    fn dps_matches(current: &mut Box<Node>, ip: &[char]) -> Option<Rc<Interface>> {
        if ip.is_empty()
            && let Some(interface) = current.interface.as_ref()
        {
            return Some(interface.clone()); // Cloning an RC is O(1)!
        }
        if !ip.is_empty()
            && let Some(next) = Self::get_next(current, ip[0])
        {
            Self::dps_matches(next, &ip[1..])
        } else {
            None
        }
    }

    fn dps_add(current: &mut Box<Node>, ip: &[char], interface: Rc<Interface>) {
        if ip.is_empty() {
            current.interface = Some(interface);
        } else {
            let next = Self::get_or_create_next(current, ip[0]);
            Self::dps_add(next, &ip[1..], interface);
        }
    }

    fn dps_del(current: &mut Box<Node>, ip: &[char]) -> Option<Rc<Interface>> {
        if ip.is_empty()
            && let Some(interface) = current.interface.take()
        {
            return Some(interface);
        }
        if !ip.is_empty()
            && let Some(next) = Self::get_next(current, ip[0])
        {
            return Self::dps_del(next, &ip[1..]);
        }
        None
    }

    fn get_or_create_next(current: &mut Box<Node>, ch: char) -> &mut Box<Node> {
        match ch {
            '0' => current.zero.get_or_insert_with(|| Box::new(Node::new())),
            '1' => current.one.get_or_insert_with(|| Box::new(Node::new())),
            _ => panic!("Invalid char input: {:?}", ch),
        }
    }

    fn get_next(current: &mut Box<Node>, ch: char) -> Option<&mut Box<Node>> {
        match ch {
            '0' => {
                if let Some(next) = current.zero.as_mut() {
                    Some(next)
                } else {
                    None
                }
            }
            '1' => {
                if let Some(next) = current.one.as_mut() {
                    Some(next)
                } else {
                    None
                }
            }
            _ => panic!("Invalid char input: {:?}", ch),
        }
    }
}

impl Default for RoutingTrie {
    fn default() -> Self {
        Self::new()
    }
}
