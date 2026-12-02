pub fn parse_ip(ip: &str, mut submask: u8) -> Vec<char> {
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
    
    assert_eq!(submask, 0, "The IP is shorter then the submask!");
    binary_ip
}