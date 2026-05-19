use clap::Parser;
use k256::{elliptic_curve::sec1::ToEncodedPoint, SecretKey};
use rand::{RngCore, SeedableRng};
use rand_chacha::ChaCha20Rng;
use sha3::{Digest, Keccak256};
use std::{
    fs,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

// ── CLI definition ────────────────────────────────────────────────────────────

#[derive(Parser, Clone)]
#[command(
    name       = "eth-vanity",
    version    = "1.0.0",
    about      = "Multi-threaded ETH Vanity Address Generator (Rust)",
    after_help = "\
Examples:
  eth-vanity -p dead -t 8
  eth-vanity -s cafe -t 4 -o wallet.env
  eth-vanity -m 1337 -t 8
  eth-vanity -p dead -m beef -s cafe -t 16
  eth-vanity -p 0000 -t $(nproc)
  eth-vanity -p DeAd -c -t 8        (case-sensitive EIP-55 checksum)

Notes:
  * Pattern adalah hex character: 0-9 dan a-f
  * Strip '0x' dari pattern -- ditambahkan otomatis
  * Hasil disimpan ke output file (default: .env)
  * JANGAN share private key atau commit .env ke git
"
)]
struct Args {
    /// Hex pattern ADDRESS harus DIMULAI (setelah 0x)
    #[arg(short = 'p', long, default_value = "")]
    prefix: String,

    /// Hex pattern ADDRESS harus DIAKHIRI
    #[arg(short = 's', long, default_value = "")]
    suffix: String,

    /// Hex pattern yang ada DI MANA SAJA dalam address (tengah)
    #[arg(short = 'm', long, default_value = "")]
    contains: String,

    /// Jumlah thread paralel (default: jumlah logical CPU)
    #[arg(short = 't', long, default_value_t = num_cpus::get())]
    threads: usize,

    /// Case-sensitive matching (cocokkan EIP-55 checksum address)
    #[arg(short = 'c', long)]
    case_sensitive: bool,

    /// Path file output
    #[arg(short = 'o', long, default_value = ".env")]
    output: String,
}

// ── Result type ───────────────────────────────────────────────────────────────

struct FoundWallet {
    address:     String, // EIP-55 checksummed, with 0x prefix
    private_key: String, // hex, with 0x prefix
}

// ── Crypto helpers ────────────────────────────────────────────────────────────

/// Derive Ethereum address bytes from a 32-byte private key.
/// Returns None for the astronomically rare invalid key.
#[inline(always)]
fn derive_address(key: &[u8; 32]) -> Option<[u8; 20]> {
    let sk      = SecretKey::from_slice(key).ok()?;
    let encoded = sk.public_key().to_encoded_point(false); // 04 || x || y
    let hash    = Keccak256::digest(&encoded.as_bytes()[1..]); // drop 0x04 → 64 bytes
    Some(hash[12..].try_into().expect("slice length"))
}

/// EIP-55 mixed-case checksum hex (without 0x) for an address.
fn eip55_hex(addr: &[u8; 20]) -> String {
    let lower = hex::encode(addr);
    let hash  = Keccak256::digest(lower.as_bytes());
    lower
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if c.is_ascii_alphabetic() {
                let nib = if i % 2 == 0 { hash[i / 2] >> 4 } else { hash[i / 2] & 0xf };
                if nib >= 8 { c.to_ascii_uppercase() } else { c }
            } else {
                c
            }
        })
        .collect()
}

// ── Pattern matching ──────────────────────────────────────────────────────────

/// Check if address matches all supplied patterns.
/// Patterns must already be normalised (lowercased if !case_sensitive).
#[inline(always)]
fn is_match(addr: &[u8; 20], prefix: &str, suffix: &str, contains: &str, case_sensitive: bool) -> bool {
    // case_sensitive → compare EIP-55 mixed-case hex
    // otherwise     → compare plain lowercase hex (hex::encode gives lowercase)
    let hex = if case_sensitive { eip55_hex(addr) } else { hex::encode(addr) };
    if !prefix.is_empty()   && !hex.starts_with(prefix)   { return false; }
    if !suffix.is_empty()   && !hex.ends_with(suffix)     { return false; }
    if !contains.is_empty() && !hex.contains(contains)    { return false; }
    true
}

// ── Formatting helpers ────────────────────────────────────────────────────────

fn fmt_num(n: u64) -> String {
    n.to_string()
        .as_bytes()
        .rchunks(3)
        .rev()
        .map(|b| std::str::from_utf8(b).unwrap())
        .collect::<Vec<_>>()
        .join(",")
}

/// Simple UTC ISO-8601 timestamp without external crates.
fn now_utc() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let (d, t) = (secs / 86400, secs % 86400);
    let (h, m, s) = (t / 3600, (t % 3600) / 60, t % 60);
    let mut year = 1970u32;
    let mut rem  = d as u32;
    loop {
        let dy = if (year % 4 == 0 && year % 100 != 0) || year % 400 == 0 { 366 } else { 365 };
        if rem < dy { break; }
        rem -= dy;
        year += 1;
    }
    let leap = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let mo_days = [31u32, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    let (mut mo, mut day) = (1u32, rem);
    for &dm in &mo_days { if day < dm { break; } day -= dm; mo += 1; }
    format!("{year:04}-{mo:02}-{:02}T{h:02}:{m:02}:{s:02}Z", day + 1)
}

// ── Main ──────────────────────────────────────────────────────────────────────

fn main() {
    let mut args = Args::parse();

    // ── Validation ────────────────────────────────────────────────────────────
    if args.prefix.is_empty() && args.suffix.is_empty() && args.contains.is_empty() {
        eprintln!("Error: specify at least --prefix (-p), --suffix (-s), or --contains (-m)");
        std::process::exit(1);
    }

    // Strip leading "0x" / "0X"
    for p in [&mut args.prefix, &mut args.suffix, &mut args.contains] {
        if p.to_lowercase().starts_with("0x") { *p = p[2..].to_string(); }
    }

    let is_hex = |s: &str| s.chars().all(|c| c.is_ascii_hexdigit());
    if !is_hex(&args.prefix)   { eprintln!("Error: prefix contains non-hex characters");   std::process::exit(1); }
    if !is_hex(&args.suffix)   { eprintln!("Error: suffix contains non-hex characters");   std::process::exit(1); }
    if !is_hex(&args.contains) { eprintln!("Error: contains contains non-hex characters"); std::process::exit(1); }
    if args.contains.len() > 38 { eprintln!("Error: --contains terlalu panjang (max 38)"); std::process::exit(1); }
    if args.threads == 0 { eprintln!("Error: --threads must be >= 1"); std::process::exit(1); }

    // Normalise patterns for matching (lowercase when not case-sensitive)
    let (mp, ms, mc) = if args.case_sensitive {
        (args.prefix.clone(), args.suffix.clone(), args.contains.clone())
    } else {
        (args.prefix.to_lowercase(), args.suffix.to_lowercase(), args.contains.to_lowercase())
    };

    // ── Difficulty estimate ───────────────────────────────────────────────────
    let pat_len = mp.len() + ms.len() + mc.len();
    let slots   = if !mc.is_empty() { (40 - mc.len() + 1) as f64 } else { 1.0 };
    let diff    = 16f64.powi(pat_len as i32) / slots;

    // ── Banner ────────────────────────────────────────────────────────────────
    let sep = format!("  {}", "-".repeat(51));
    println!();
    println!("  +---------------------------------------------------+");
    println!("  |     ETH  Vanity  Address  Generator  (Rust)       |");
    println!("  +---------------------------------------------------+");
    println!();
    println!("  Configuration");
    println!("{sep}");
    if !mp.is_empty() { println!("  Prefix           : 0x{mp}..."); }
    if !mc.is_empty() { println!("  Contains (tengah): ...{mc}..."); }
    if !ms.is_empty() { println!("  Suffix           : ...{ms}"); }
    println!("  Threads          : {}", args.threads);
    println!("  Case-Sensitive   : {}", args.case_sensitive);
    println!("  Output file      : {}", args.output);
    println!("{sep}");
    println!("  Pattern length   : {pat_len} hex chars");
    println!("  Avg difficulty   : 1 in {:.0}", diff);
    println!("  ~Attempts/thread : {}", fmt_num((diff / args.threads as f64).ceil() as u64));
    println!("{sep}");
    println!();
    if pat_len >= 8 {
        println!("  [!!] Long pattern -- this may take a very long time.\n");
    }
    println!("  Searching... (Ctrl+C to abort)\n");

    // ── Shared state ──────────────────────────────────────────────────────────
    let found:  Arc<AtomicBool>              = Arc::new(AtomicBool::new(false));
    let total:  Arc<AtomicU64>               = Arc::new(AtomicU64::new(0));
    let result: Arc<Mutex<Option<FoundWallet>>> = Arc::new(Mutex::new(None));
    let start = Instant::now();

    // ── Progress thread ───────────────────────────────────────────────────────
    let found_p = Arc::clone(&found);
    let total_p = Arc::clone(&total);
    let progress = thread::spawn(move || {
        while !found_p.load(Ordering::Relaxed) {
            thread::sleep(Duration::from_millis(250));
            let n   = total_p.load(Ordering::Relaxed);
            let sec = start.elapsed().as_secs_f64().max(0.001);
            eprint!(
                "\r  Attempts: {:>14} | Speed: {:>12.0}/s | Elapsed: {:.1}s   ",
                fmt_num(n), n as f64 / sec, sec
            );
        }
    });

    // ── Worker threads ────────────────────────────────────────────────────────
    let mut handles = Vec::with_capacity(args.threads);

    for _ in 0..args.threads {
        let found   = Arc::clone(&found);
        let total   = Arc::clone(&total);
        let result  = Arc::clone(&result);
        // Clone patterns for each thread
        let t_prefix   = mp.clone();
        let t_suffix   = ms.clone();
        let t_contains = mc.clone();
        let cs = args.case_sensitive;

        handles.push(thread::spawn(move || {
            // Each thread has its own CSPRNG seeded from OS entropy
            let mut rng   = ChaCha20Rng::from_entropy();
            let mut key   = [0u8; 32];
            let mut local = 0u64; // attempts since last batch-report

            loop {
                if found.load(Ordering::Relaxed) {
                    // Another thread won — report remaining attempts
                    total.fetch_add(local, Ordering::Relaxed);
                    break;
                }

                rng.fill_bytes(&mut key);

                // Skip the all-zero key (invalid for secp256k1, astronomically rare)
                if key == [0u8; 32] { continue; }

                local += 1;

                // Derive address; skip if key happened to be out of range
                let Some(addr) = derive_address(&key) else { continue };

                if is_match(&addr, &t_prefix, &t_suffix, &t_contains, cs) {
                    // First thread to set found=true wins
                    if !found.swap(true, Ordering::Relaxed) {
                        total.fetch_add(local, Ordering::Relaxed);
                        *result.lock().unwrap() = Some(FoundWallet {
                            address:     format!("0x{}", eip55_hex(&addr)),
                            private_key: format!("0x{}", hex::encode(key)),
                        });
                    }
                    return;
                }

                // Batch-report progress every 10 000 attempts to reduce atomic overhead
                if local % 10_000 == 0 {
                    total.fetch_add(10_000, Ordering::Relaxed);
                    local = 0;
                }
            }
        }));
    }

    for h in handles { h.join().unwrap(); }
    let _ = progress.join();

    // ── Display result ────────────────────────────────────────────────────────
    let w       = result.lock().unwrap().take().expect("no result");
    let total_n = total.load(Ordering::Relaxed);
    let elapsed = start.elapsed().as_secs_f64();
    let speed   = total_n as f64 / elapsed.max(0.001);

    // Clear the progress line
    eprint!("\r{:<80}\r", "");

    println!("\n  [OK] Address found!");
    println!("{sep}");
    println!("  Address     : {}", w.address);
    println!("  Private Key : {}", w.private_key);
    println!("{sep}");
    println!("  Total Attempts : {}", fmt_num(total_n));
    println!("  Avg Speed      : {:.0}/s", speed);
    println!("  Time Elapsed   : {:.2}s", elapsed);
    println!();

    // ── Write .env ────────────────────────────────────────────────────────────
    let now = now_utc();
    let mut lines = vec![
        "# ============================================================".to_string(),
        format!("#  ETH Vanity Address (Rust) - Generated {now}"),
        "# ============================================================".to_string(),
        format!("#  prefix=\"{}\"  contains=\"{}\"  suffix=\"{}\"", args.prefix, args.contains, args.suffix),
        format!("#  Attempts {}  |  Speed ~{:.0}/s  |  Time {:.2}s", fmt_num(total_n), speed, elapsed),
        "# ============================================================".to_string(),
        "#  WARNING: Keep this file private. NEVER commit to git.".to_string(),
        "# ============================================================".to_string(),
        String::new(),
        format!("ETH_ADDRESS={}", w.address),
        format!("ETH_PRIVATE_KEY={}", w.private_key),
        String::new(),
        format!("ETH_PATTERN_PREFIX={}", args.prefix),
    ];
    if !args.contains.is_empty() {
        lines.push(format!("ETH_PATTERN_CONTAINS={}", args.contains));
    }
    lines.extend([
        format!("ETH_PATTERN_SUFFIX={}", args.suffix),
        format!("ETH_GENERATED_AT={now}"),
        format!("ETH_TOTAL_ATTEMPTS={total_n}"),
    ]);

    match fs::write(&args.output, lines.join("\n")) {
        Ok(()) => {
            // Set permission 600 on Unix systems
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = fs::set_permissions(&args.output, fs::Permissions::from_mode(0o600));
                println!("  [OK] Saved to: {}", args.output);
                println!("  [OK] Permissions set to 600 (owner read/write only)");
            }
            #[cfg(not(unix))]
            println!("  [OK] Saved to: {}", args.output);
        }
        Err(e) => eprintln!("  Error writing file: {e}"),
    }

    println!();
    println!("  !! SECURITY WARNING !!");
    println!("  Never share your private key with anyone.");
    println!("  Make sure .env is in .gitignore.");
    println!();
}
