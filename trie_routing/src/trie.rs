struct Node {
    interface: bool,
    zero: Option<Box<Node>>,
    one: Option<Box<Node>>,
}

impl Node {
    fn new() -> Self {
        Self {
            interface: false,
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

    pub fn add_route(&mut self, ip: &str, submask: u8) {
        let network_id = parse_ip(ip, submask);
        Self::dps_add(&mut self.head, &network_id);
    }

    pub fn remove_route(&mut self, ip: &str, submask: u8) {
        let network_id = parse_ip(ip, submask);
        Self::dps_del(&mut self.head, &network_id);
    }

    /*pub fn ip_match(&mut self, ip: &str, submask: u8) -> bool {


        true
    }

    fn dps_matches(current: &mut Box<Node>, ip: &[char]) -> bool {
        if ip.is_empty() {
            return current.interface
        }
        match

        true
    }*/

    fn dps_add(current: &mut Box<Node>, ip: &[char]) {
        if ip.is_empty() {
            current.interface = true;
            return;
        }
        let next = Self::get_or_create_next(current, ip[0]);
        Self::dps_add(next, &ip[1..]);
    }

    fn dps_del(current: &mut Box<Node>, ip: &[char]) {
        if ip.is_empty() {
            current.interface = false;
        }
        if let Some(next) = Self::get_next(current, ip[0]) {
            Self::dps_del(next, &ip[1..]);
        }
    }

    fn get_or_create_next(current: &mut Box<Node>, ch: char) -> &mut Box<Node> {
        match ch {
            '0' => {
                current.zero.get_or_insert_with(|| Box::new(Node::new()))
            }
            '1' => {
                current.one.get_or_insert_with(|| Box::new(Node::new()))
            }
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

fn parse_ip(ip: &str, mut submask: u8) -> Vec<char> {
    let split_ip: Vec<&str> = ip.split(".").collect();
    let mut binary_ip: Vec<char> = Vec::new();

    for octet in split_ip {
        let num_octet = octet
            .parse::<u8>()
            .unwrap_or_else(|_| panic!("Invalid IP octet: {}", octet));
        let binary_octet = format!("{:08b}", num_octet);

        for bit in binary_octet.chars() {
            if submask == 0 {
                return binary_ip;
            } else {
                submask -= 1
            }
            binary_ip.push(bit);
        }
    }

    binary_ip
}
