fn main() {
    const CHAR_MAP: &[u8] =
        "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_bytes();

    let res = base64_encode("hello", CHAR_MAP);
    println!("hello encoded to base64: {}", res);
    let decoded = base64_decode(&res, CHAR_MAP);
    println!("{} decoded from base64: {}", res, decoded);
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
    let len = ((s_bytes.len() + 2) / 3) * 4;
    let mut buf: Vec<u8> = vec![0; len];

    let mut i: usize = 0;
    while i < s_bytes.len() {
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

fn base64_decode(s: &str, char_map: &[u8]) -> String {
    let s_bytes = s.as_bytes();
    let mut len = (s_bytes.len() * 3) / 4;
    if s_bytes[s_bytes.len() - 2] == '=' as u8 {
        len -= 2;
    } else if s_bytes[s_bytes.len() - 1] == '=' as u8 {
        len -= 1;
    }
    let mut buf: Vec<u8> = vec![0; len];

    let mut i: usize = 0;
    while i < s_bytes.len() {
        let base_index = (i * 3) / 4;
        if s_bytes[i + 2] == '=' as u8 {
            let num_val = (((char_to_bin(char_map, s_bytes[i]) as u32) << 6)
                + char_to_bin(char_map, s_bytes[i + 1]) as u32)
                >> 4;
            buf[base_index] = num_val as u8;
        } else if s_bytes[i + 3] == '=' as u8 {
            let mut num_val = (char_to_bin(char_map, s_bytes[i]) as u32) << 12;
            num_val += (char_to_bin(char_map, s_bytes[i + 1]) as u32) << 6;
            num_val += char_to_bin(char_map, s_bytes[i + 2]) as u32;
            num_val = num_val >> 2;
            buf[base_index + 1] = (num_val % (1 << 8)) as u8;
            num_val = num_val >> 8;
            buf[base_index] = (num_val % (1 << 8)) as u8;
        } else {
            let mut num_val = (char_to_bin(char_map, s_bytes[i]) as u32) << 18;
            num_val += (char_to_bin(char_map, s_bytes[i + 1]) as u32) << 12;
            num_val += (char_to_bin(char_map, s_bytes[i + 2]) as u32) << 6;
            num_val += char_to_bin(char_map, s_bytes[i + 3]) as u32;
            buf[base_index + 2] = (num_val % (1 << 8)) as u8;
            num_val = num_val >> 8;
            buf[base_index + 1] = (num_val % (1 << 8)) as u8;
            num_val = num_val >> 8;
            buf[base_index] = (num_val % (1 << 8)) as u8;
        }
        i += 4;
    }
    String::from_utf8_lossy(&buf).into_owned()
}
