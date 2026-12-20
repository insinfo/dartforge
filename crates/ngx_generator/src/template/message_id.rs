//! The hashes that identify a message.

fn word(b: &[u8], i: usize) -> u32 {
    u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]])
}

fn mix(a: &mut u32, b: &mut u32, c: &mut u32) {
    let step = |x: &mut u32, y: u32, z: u32, shifted: u32| {
        *x = x.wrapping_sub(y).wrapping_sub(z) ^ shifted
    };
    step(a, *b, *c, *c >> 13);
    step(b, *c, *a, *a << 8);
    step(c, *a, *b, *b >> 13);
    step(a, *b, *c, *c >> 12);
    step(b, *c, *a, *a << 16);
    step(c, *a, *b, *b >> 5);
    step(a, *b, *c, *c >> 3);
    step(b, *c, *a, *a << 10);
    step(c, *a, *b, *b >> 15);
}

fn hash32(bytes: &[u8], mut c: u32) -> u32 {
    let (mut a, mut b) = (0x9e37_79b9_u32, 0x9e37_79b9_u32);
    let (chunks, rest) = bytes.as_chunks::<12>();
    for w in chunks {
        a = a.wrapping_add(word(w, 0));
        b = b.wrapping_add(word(w, 4));
        c = c.wrapping_add(word(w, 8));
        mix(&mut a, &mut b, &mut c);
    }
    c = c.wrapping_add(bytes.len() as u32);
    let mut last = [0_u8; 12];
    // The low byte of the third word holds the length.
    let (head, tail) = rest.split_at(rest.len().min(8));
    last[..head.len()].copy_from_slice(head);
    last[9..9 + tail.len()].copy_from_slice(tail);
    a = a.wrapping_add(word(&last, 0));
    b = b.wrapping_add(word(&last, 4));
    c = c.wrapping_add(word(&last, 8));
    mix(&mut a, &mut b, &mut c);
    c
}

fn fingerprint(text: &str) -> u64 {
    let bytes = text.as_bytes();
    let (mut hi, mut lo) = (hash32(bytes, 0), hash32(bytes, 102_072));
    if hi == 0 && lo <= 1 {
        hi ^= 0x130f_9bef;
        lo ^= 0x94a0_a928;
    }
    u64::from(hi) << 32 | u64::from(lo)
}

/// The decimal identifier of a message with a meaning.
pub(super) fn message_id(text: &str, meaning: &str) -> String {
    let mut id = fingerprint(text);
    if !meaning.is_empty() {
        id = id.rotate_left(1).wrapping_add(fingerprint(meaning));
    }
    (id & 0x7fff_ffff_ffff_ffff).to_string()
}

/// The SHA-1 digest of `text` in hexadecimal.
pub(super) fn sha1(text: &str) -> String {
    let mut bytes = text.as_bytes().to_vec();
    let bits = bytes.len() as u64 * 8;
    bytes.push(0x80);
    while bytes.len() % 64 != 56 {
        bytes.push(0);
    }
    bytes.extend(bits.to_be_bytes());
    let mut h = [
        0x6745_2301_u32,
        0xefcd_ab89,
        0x98ba_dcfe,
        0x1032_5476,
        0xc3d2_e1f0,
    ];
    for block in bytes.as_chunks::<64>().0 {
        let mut w = [0_u32; 80];
        for (i, b) in block.as_chunks::<4>().0.iter().enumerate() {
            w[i] = u32::from_be_bytes(*b);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() {
            let (f, k) = match i {
                0..20 => (b & c | !b & d, 0x5a82_7999),
                20..40 => (b ^ c ^ d, 0x6ed9_eba1),
                40..60 => (b & c | b & d | c & d, 0x8f1b_bcdc),
                _ => (b ^ c ^ d, 0xca62_c1d6_u32),
            };
            let t = a
                .rotate_left(5)
                .wrapping_add(f)
                .wrapping_add(e)
                .wrapping_add(k)
                .wrapping_add(*w);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (h, x) in h.iter_mut().zip([a, b, c, d, e]) {
            *h = h.wrapping_add(x);
        }
    }
    h.iter().map(|x| format!("{x:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::{message_id, sha1};

    #[test]
    fn sha1_of_known_texts() {
        assert_eq!(sha1("abc"), "a9993e364706816aba3e25717850c26c9cd0d89d");
        assert_eq!(sha1(""), "da39a3ee5e6b4b0d3255bfef95601890afd80709");
    }

    #[test]
    fn message_ids_are_those_of_angular() {
        for (text, id) in [
            ("", "4416290763660062288"),
            ("View", "2509141182388535183"),
            ("  Spaced  Out  ", "3976450302996657536"),
            ("Last Name", "4407559560004943843"),
            ("First Name", "6028371114637047813"),
            ("Hello world!", "3022994926184248873"),
            ("Jalape\u{f1}o", "8054366208386598941"),
            ("by AUTHOR (YEAR)", "7036633296476174078"),
            ("NAME took a trip to DESTINATION.", "768490705511913603"),
            ("The set of SET_NAME is {XXX, ...}.", "135956960462609535"),
            (
                "START_BOLDNUMEND_BOLD of START_BOLDmillionsEND_BOLD",
                "29997634073898638",
            ),
        ] {
            assert_eq!(message_id(text, ""), id, "{text}");
        }
        assert_ne!(message_id("View", "a meaning"), message_id("View", ""));
    }
}
