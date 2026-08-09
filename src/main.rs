fn main() {
    const CHAR_MAP: &[u8] =
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_bytes();

    let res = base64_encode("hello", CHAR_MAP);

    println!("{}", res);
}

fn bin_to_char(char_map: &[u8], i: u8) -> u8 {
    return char_map[i as usize];
}

fn char_to_bin(char_map: &[u8], c: u8) -> u8 {
    let mut res = 0;
    for (i, &ch) in char_map.iter().enumerate() {
        if ch == c {
            res = i as u8;
            break;
        }
    }
    res
}

fn base64_encode(s: &str, char_map: &[u8]) -> String {
    let s_bytes = s.as_bytes();
    let len = ((s.len() + 2) / 3) * 4;
    let mut buf: Vec<u8> = vec![0; len];

    let mut i: usize = 0;
    while i < s.len() {
        if i + 2 < s_bytes.len() {
            let mut num_val = ((s_bytes[i] as u32) << 16)
                + ((s_bytes[i + 1] as u32) << 8)
                + (s_bytes[i + 2] as u32);
            let mut j: usize = 0;
            let base_index = (i * 4) / 3;
            while num_val > 0 {
                buf[base_index + 3 - j] = bin_to_char(char_map, (num_val % (1 << 6)) as u8);
                num_val = num_val >> 6;
                j += 1;
            }
        } else if i + 1 < s_bytes.len() {
            let mut num_val = ((s_bytes[i] as u32) << 10) + ((s_bytes[i + 1] as u32) << 2);
            let mut j: usize = 0;
            let base_index = (i * 4) / 3;
            buf[base_index + 3] = '=' as u8;
            while num_val > 0 {
                buf[base_index + 2 - j] = bin_to_char(char_map, (num_val % (1 << 6)) as u8);
                num_val = num_val >> 6;
                j += 1;
            }
        } else {
            let mut num_val = (s_bytes[i] as u32) << 4;
            let mut j: usize = 0;
            let base_index = (i * 4) / 3;
            buf[base_index + 3] = '=' as u8;
            buf[base_index + 2] = '=' as u8;
            while num_val > 0 {
                buf[base_index + 1 - j] = bin_to_char(char_map, (num_val % (1 << 6)) as u8);
                num_val = num_val >> 6;
                j += 1;
            }
        }
        i += 3;
    }
    String::from_utf8_lossy(&buf).into_owned()
}
