use crate::trie::RoutingTrie;

pub mod trie;
pub mod parse;

fn main() {
    let mut router = RoutingTrie::new();
    router.add_route("192.168.1.0", 24);
    router.add_route("172.16.0.0", 16);
    router.add_route("10.0.0.0", 8);

    println!("Routing to 192.168.1.15/24 is {}.",
             if router.ip_match("192.168.1.15",24) {"possible"} else {"not possible"}
    );
    println!("Routing to 192.168.1.44/16 is {}.",
             if router.ip_match("192.168.1.44",16) {"possible"} else {"not possible"}
    );
    println!("Routing to 172.16.1.15/16 is {}.",
             if router.ip_match("172.16.1.15",16) {"possible"} else {"not possible"}
    );
    println!("Routing to 10.54.132.77/8 is {}.",
             if router.ip_match("10.54.132.77",8) {"possible"} else {"not possible"}
    );
    println!("Routing to 0.0.0.0/8 is {}.",
             if router.ip_match("0.0.0.0",8) {"possible"} else {"not possible"}
    );
    println!("Routing to 20.0.0.0/8 is {}.",
             if router.ip_match("0.0.0.0",8) {"possible"} else {"not possible"}
    );
}
