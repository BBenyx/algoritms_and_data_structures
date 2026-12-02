use crate::interface::Interface;
use crate::trie::RoutingTrie;
use std::rc::Rc;

pub mod interface;
pub mod parse;
pub mod trie;

fn main() {
    let mut router = RoutingTrie::new();
    let i1 = Rc::new(Interface::new("FastEthernet1"));
    let i2 = Rc::new(Interface::new("FastEthernet2"));
    let i3 = Rc::new(Interface::new("FastEthernet3"));

    router.add_route("192.168.1.0", 24, i1.clone());
    router.add_route("172.16.0.0", 16, i2.clone());
    router.add_route("10.0.0.0", 8, i3.clone());

    println!(
        "192.168.1.15/24 routed to interface: {:?}.",
        router.ip_match("192.168.1.15", 24)
    );
    println!(
        "192.168.1.44/16 routed to interface: {:?}.",
        router.ip_match("192.168.1.44", 16)
    );
    println!(
        "172.16.1.15/16 routed to interface: {:?}.",
        router.ip_match("172.16.1.15", 16)
    );
    println!(
        "172.16.240.2/16 routed to interface: {:?}.",
        router.ip_match("172.16.1.15", 16)
    );
    println!(
        "10.54.132.77/8 routed to interface: {:?}.",
        router.ip_match("10.54.132.77", 8)
    );
    println!(
        "0.0.0.0/8 routed to interface: {:?}.",
        router.ip_match("0.0.0.0", 8)
    );
    println!(
        "20.0.0.0/8 routed to interface: {:?}.",
        router.ip_match("20.0.0.0", 8)
    );
}
