//! Golden data for the f32 writer and the typed readers added in tigr_json v0.3.0, produced by
//! serde_json 1.0.157 (zmij float printing). Not covered, by design: a `usize` above 2^63-1, a struct\n//! read from a JSON array. Usage: `cargo run -- OUT_DIR` writes golden_f32.txt and golden_dec.txt.

use serde::Deserialize;

#[derive(Deserialize, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Kind {
    A,
    B,
    #[serde(other)]
    Other,
}

fn default_kind() -> Kind {
    Kind::A
}

#[derive(Deserialize, Debug)]
#[serde(default)]
struct T {
    f: f32,
    g: f64,
    u: u16,
    b: u8,
    n: usize,
    #[serde(default = "default_kind")]
    k: Kind,
    o: Option<String>,
}

impl Default for T {
    fn default() -> Self {
        T { f: 1.5, g: 2.5, u: 7, b: 9, n: 11, k: Kind::A, o: None }
    }
}

fn main() {
    let dir = std::env::args().nth(1).expect("usage: gen_f32 OUT_DIR");
    std::fs::create_dir_all(&dir).unwrap();
    // f32 text: `bits text` per line.
    let mut out = String::new();
    let mut x: u64 = 0x9E37_79B9_7F4A_7C15;
    let mut next = || {
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    };
    let mut bits: Vec<u32> = vec![0, 0x8000_0000, 1, 0x7f7f_ffff, 0xff7f_ffff, 0x0080_0000, 0x3f80_0000, 0x3fd9_999a, 0x4b80_0000, 0x4b80_0001, 0x7f80_0000, 0x7fc0_0000];
    for e in -50..=45 {
        for m in [1.0f64, 1.5, 9.99, 1.2345678, 5.0000005, 3.4028235] {
            bits.push(((m * 10f64.powi(e)) as f32).to_bits());
        }
    }
    for k in -30..=30 {
        bits.push(2f32.powi(k).to_bits());
    }
    for _ in 0..4000 {
        bits.push((next() >> 16) as u32);
    }
    for b in bits {
        let f = f32::from_bits(b);
        // NaN payloads are not kept by the Tigr side (it holds 64-bit floats), so only the text matters.
        out.push_str(&format!("{:08x} {}\n", if f.is_nan() { 0x7fc0_0000 } else { b }, serde_json::to_string(&f).unwrap()));
    }
    std::fs::write(format!("{dir}/golden_f32.txt"), out).unwrap();

    // typed readers: `json<TAB>result`.
    let inputs = [
        "{}", "{\"f\":1}", "{\"f\":1e2}", "{\"f\":-0.1}", "{\"f\":3.4028236e38}", "{\"f\":1e39}", "{\"f\":\"x\"}", "{\"f\":null}", "{\"g\":5}", "{\"g\":1e300}", "{\"g\":null}",
        "{\"u\":65535}", "{\"u\":65536}", "{\"u\":-1}", "{\"u\":1.0}", "{\"u\":null}", "{\"b\":255}", "{\"b\":256}", "{\"b\":\"1\"}", "{\"n\":0}", "{\"n\":9223372036854775807}",
        "{\"n\":-1}", "{\"n\":1.5}", "{\"k\":\"a\"}", "{\"k\":\"b\"}", "{\"k\":\"zzz\"}", "{\"k\":\"A\"}", "{\"k\":1}", "{\"k\":null}", "{\"o\":null}", "{\"o\":\"x\"}", "{\"o\":1}",
        "{\"f\":2,\"g\":3,\"u\":4,\"b\":5,\"n\":6,\"k\":\"b\",\"o\":\"s\"}", "null", "{\"zzz\":1}", "{\"f\":1,\"f\":2}", "{\"zzz\":1,\"zzz\":2}", "{\"o\":null,\"o\":\"x\"}",
    ];
    let mut dec = String::new();
    for inp in inputs {
        let r = match serde_json::from_str::<T>(inp) {
            Ok(t) => format!("ok f={:08x} g={} u={} b={} n={} k={:?} o={:?}", t.f.to_bits(), serde_json::to_string(&t.g).unwrap(), t.u, t.b, t.n, t.k, t.o),
            Err(_) => "err".to_string(),
        };
        dec.push_str(&format!("{inp}\t{r}\n"));
    }
    std::fs::write(format!("{dir}/golden_dec.txt"), dec).unwrap();
}