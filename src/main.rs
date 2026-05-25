use rayon::prelude::*;
use rand::prelude::*;
use rand::distr::{Alphabetic, Alphanumeric};
use rand::rng;
use rand::Rng;
use num_cpus;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use std::thread::{spawn, sleep};
use std::ops::Range;

const HOUR_TIME_SECONDS: u64 = 60*60;
const MINUTES_IN_HOUR: u64 = 60;


fn time_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_nanos() as u64
}

fn time_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or(Duration::ZERO)
        .as_secs() as u64
}

#[derive(PartialEq, Clone, Copy)]
enum Shipmates {    // or Shipmast?
    ReadDictionary, // open 'keys.as' and 'tome.as'
    JumbleWords,    // locks alphabet used, brute keys of len 'n'
    PlayScrabble,   // locks the key, brute force from range of keyed alphabets
}

fn main() -> io::Result<()> {
    //let defualt_chest = ("OBKRUOXOGHULBSOLIFBBWFLRVQQPRNGKSSOTWTQSJQSSEKZZWATJKLUDIAWINFBNYPVTTMZFPKWGDKZXTJCDIGKUHUAUEKCAR");
    let defualt_chest = String::from("OBKRUOXOGHULBSOLIFBBWFLRVQQPRNGKSSOTWTQSJQSSEKZZWATJKLUDIAWINFBNYPVTTMZFPKWGDKZXTJCDIGKUHUAUEKCAR");
    let default_keys = String::from("HOIST THE COLOURS HIGH HEAVE HO THIEVES AND BEGGERS NEVER SHALL WE DIE");
    let default_tome = String::from("ABCDEFGHIJKLMNOPQRSTUVWXYZ");
    let default_bounty = String::from("BETWEEN SUBTLE SHADING AND THE ABSENCE OF LIGHT LIES THE NUANCE OF ILLUSION");
    println!(".. vigor:\n..\n..\n..\n..\n..\n..");

    //let program_relax =

    println!("\t A -> Search for Treasure Chests,\n\t S -> Read the Map,\n\t D -> Sail the Open Sea ");
    println!(" Captain, what shall we do? ");

    let cipher_as = load_path("chest.as", &defualt_chest)?
        .to_uppercase();
    let bounty_as = load_path("bounty.as", &default_bounty)?
        .split_whitespace()
        .map(|s| s.to_uppercase())
        .collect::<Vec<_>>();

    /*let keys_as = load_path("keys.as", "DEFAULT")?
        .split_whitespace()
        .map(|s| s.to_uppercase())
        .collect::<Vec<_>>();
    let tomes_as = load_path("tomes.as", "ABCDEFGHIJKLMNOPQRSTUVWXYZ")?
        .lines()
        .map(|l| l.trim().to_uppercase())
        .collect::<Vec<_>>();*/

    let mut chosen = String::new();
    print!(" ");
    io::stdin().read_line(&mut chosen)?;
    let play_games = match chosen.to_uppercase().trim() {
        "A" => Shipmates::JumbleWords,
        "S" => Shipmates::PlayScrabble,
        //"D" => Shipmates::ReadDictionary,
        _ => Shipmates::ReadDictionary,
    };

    let mut ranger = 0;
    if play_games != Shipmates::ReadDictionary {
        println!(" range: ");
        let mut r_str = String::new();
        io::stdin().read_line(&mut r_str)?;
        ranger = r_str.trim().parse().unwrap_or(5);
    }

    let captains_log = Arc::new(AtomicU64::new(0));
    let init_time = Instant::now();

    let (tx, rx) = mpsc::channel();
    let sub_dir  = format!("loot/{}",
        &cipher_as[..12.min(cipher_as.len())],
        //&cipher_as[..5.max(cipher_as.len())]
        );
    //let sub_dir = format!("loot/{}_{}", &cipher_as[..5.min(cipher_as.len())],
    //                                    &cipher_as[cipher_as.len().saturating_sub(5)..]);
    fs::create_dir_all(&sub_dir)?;

    let count_finds_clone = Arc::clone(&captains_log);
    println!("\n");
    spawn(move || {
        let mut final_count = 0;
        let finder_anim = [" ", ".", "o", "O", "O", "0", "8", ":", "'", " "];
        let mut anim_index = 0;

        loop {
            sleep(Duration::from_millis(198));
            let curr = count_finds_clone.load(Ordering::Relaxed);
            let speed = (curr - final_count) * 2;
            let elapse = init_time.elapsed().as_secs();
            let get_range: u64 = ranger.try_into().unwrap();
            let tt_solve = (((26^get_range)/speed)/60)/60;

            print!(
				"\r{} <time: {:02}_{:02}_{:02}>\t<speed: {} str/s>\t<checks: {}>\t",
				finder_anim[anim_index], elapse / HOUR_TIME_SECONDS,
				(elapse % HOUR_TIME_SECONDS) / MINUTES_IN_HOUR,
				elapse % MINUTES_IN_HOUR, speed, curr,
            );

            let _ = io::stdout().flush();

            final_count = curr;
            anim_index = (anim_index + 1) % finder_anim.len();
        }
    });

    let sub_dir_clone = sub_dir.clone();
    spawn(move || {
        while let Ok((key, alphabet, dec, hits)) = rx.recv() {
            let ts = time_now();
            //let found = finders_keepers(hits);
            let namefile = format!("{}/{}_{}_{:016x}.as", sub_dir_clone, alphabet, key, ts);
            //let namefile = format!("{}/{:?}_{}_{:016x}.as", sub_dir_clone, found, key, ts);
            //let namefile = format!("{}/{}_{:016x}.as", sub_dir_clone, method, ts as u64);
            let content_as = format!("
                \n\n <      KEY:  {} >
                \n\n < ALPHABET:  {} >
                \n\n <   BOUNTY:  {:?} >\n\n\n{}",
                key, alphabet, hits, dec);
            let _ = fs::write(namefile, content_as);
        }
    });

    let get_thread_count = num_cpus::get();
    let use_threads = (get_thread_count / 4) + 1;
    let pool_as = rayon::ThreadPoolBuilder::new().num_threads(use_threads).build().unwrap();

    pool_as.install(|| {
        match play_games {
            Shipmates::JumbleWords => {
                let hoist_the_colours = load_path("tomes.as", &default_tome)?
                    .lines()
                    .next()
                    .unwrap_or("ABCDEFGHIJKLNMOPQRSTUVWXYZ")
                    .to_string();
                let alphabet: Vec<char> = hoist_the_colours.chars().collect();
                let index_from_chars = precomp_map(&alphabet);

                let bounty_bytes: Vec<Vec<u8>> = bounty_as.iter()
                    .map(|s| s.to_uppercase().as_bytes().to_vec())
                    .collect();

                let min_maxer = bounty_bytes.iter().map(|w| w.len()).max().unwrap_or(1);

                (0..get_thread_count).into_par_iter().for_each(|_| {
                    //let mut rng
                    let mut rng = rng();
                    let c_bytes = cipher_as.as_bytes();
                    loop {
                        for _ in 0..4096 {
                            //let key = generate_random_key(ranger as usize, &mut rng);
                            //let k_bytes = key.as_bytes();
                            //let mut land_ahoy = true;
                            let target_word = &bounty_as[rng.random_range(0..bounty_as.len())];

                            let lower_the_mast = i_spy_with_my_little_eye(
                                &cipher_as, 
                                target_word, 
                                &alphabet, 
                                &index_from_chars);

                            let mut full_key = lower_the_mast;
                            let needs_salt = (ranger as usize).saturating_sub(full_key.len());

                            if needs_salt > 0 {
                                let salty: String = (0..needs_salt)
                                    .map(|_| alphabet[rng.random_range(0..26)])
                                    .collect();
                                full_key.push_str(&salty);
                            }

                            let dec = decry_vig(
                                &cipher_as, 
                                &full_key, 
                                &alphabet, 
                                &index_from_chars
                            );

                            if dec.starts_with(target_word) {
                                walk_the_plank(
                                    &dec, 
                                    &full_key, 
                                    &hoist_the_colours, 
                                    &bounty_as, 
                                    &tx
                                );
                            }


                            /*for i in 0..min_maxer {
                                let c_ix = index_from_chars[c_bytes[i]
                                    .to_ascii_uppercase() as usize] as i32;
                                let k_ix = index_from_chars[k_bytes[i % k_bytes.len()]
                                    .to_ascii_uppercase() as usize] as i32;
                                let p_char = alphabet[(c_ix - k_ix)
                                    .rem_euclid(26) as usize] as u8;

                                let mut polly_want_a_cracker = false;

                                for b_word in &bounty_bytes {
                                    if b_word[i] == p_char {
                                        polly_want_a_cracker = true;
                                        break;
                                    }
                                }
                                if !polly_want_a_cracker {
                                    land_ahoy = false;
                                    break;
                                }
                            }
                            if land_ahoy {
                                let dec = decry_vig(
                                    &cipher_as,
                                    &key,
                                    &alphabet,
                                    &index_from_chars);
                                walk_the_plank(
                                    &dec,
                                    &key,
                                    &hoist_the_colours,
                                    &bounty_as,
                                    &tx);
                            }*/
                            captains_log.fetch_add(1, Ordering::Relaxed);
                        }
                        sleep(Duration::from_millis(111));
                        //sleep(Duration::from_millis(333));
                    }
                });
            },
            /*Shipmates::JumbleWords => {
                let hoist_the_colours = load_path("tomes.as", &default_tome)?
                    .lines()
                    .next()
                    .unwrap_or("ABCDEFGHIJKLNMOPQRSTUVWXYZ")
                    .to_string();
                let alphabet: Vec<char> = hoist_the_colours.chars().collect();
                let index_from_chars = precomp_map(&alphabet);


                let bounty_bytes: Vec<Vec<u8>> = bounty_as.iter()
                    .map(|s| s.to_uppercase().as_bytes().to_vec())
                    .collect();

                let min_maxer = bounty_bytes.iter().map(|w| w.len()).max().unwrap_or(1);
                //let max_anchor_len = bounty_as.iter().map(|w| w.len()).max().unwrap_or(0);

                (0..get_thread_count).into_par_iter().for_each(|_| {
                    //let thread_tx = tx.clone();
                    //let max_bounty_len = bounty_as.iter().map(|w| w.len()).max().unwrap_or(5);
                    let mut rng = rng();

                    let c_bytes = cipher_as.as_bytes();

                    loop {
                        for _ in 0..4096 {
                            let key = generate_random_key(ranger as usize, &mut rng);
                            let k_bytes = key.as_bytes();

                            let mut land_ahoy = true;

                            for i in 0..min_maxer {
                                let c_ix = index_from_chars[c_bytes[i].to_ascii_uppercase() as usize] as i32;
                                let k_ix = index_from_chars[k_bytes[i % k_bytes.len()].to_ascii_uppercase() as usize] as i32;

                                let p_char = alphabet[(c_ix - k_ix).rem_euclid(26) as usize] as u8;

                                let mut polly_want_a_cracker = false;

                                for b_word in &bounty_bytes {
                                    if b_word[i] == p_char {
                                        polly_want_a_cracker = true;
                                        break;
                                    }
                                }

                                if !polly_want_a_cracker {
                                    land_ahoy = false;
                                    break;
                                }

                            }

                            if land_ahoy {
                                let dec = decry_vig(
                                    &cipher_as,
                                    &key,
                                    &alphabet,
                                    &index_from_chars);
                                walk_the_plank(
                                    &dec,
                                    &key,
                                    &hoist_the_colours,
                                    &bounty_as,
                                    &tx);
                            }


                            /*let partial = decry_vig_lazy(
                                &cipher_as,
                                &key,
                                &alphabet,
                                &index_from_chars,
                                max_anchor_len);*/

                            /*if bounty_as.iter().any(|word| partial.starts_with(word)) {
                                let dec = decry_vig(
                                    &cipher_as,
                                    &key,
                                    &alphabet,
                                    &index_from_chars);
                                walk_the_plank(
                                    &dec,
                                    &key,
                                    &hoist_the_colours,
                                    &bounty_as,
                                    &tx);
                            }*/

                            captains_log.fetch_add(1, Ordering::Relaxed);
                        }
                        sleep(Duration::from_millis(111));
                        //sleep(Duration::from_millis(333));
                    }
                });
            },*/
            /*Shipmates::JumbleWords => {
                let hoist_the_colours = load_path("tomes.as", &default_tome)?
                    .lines()
                    .next()
                    .unwrap_or("ABCDEFGHIJKLNMOPQRSTUVWXYZ")
                    .to_string();
                let alphabet: Vec<char> = hoist_the_colours.chars().collect();
                let index_from_chars = precomp_map(&alphabet);

                (0..get_thread_count).into_par_iter().for_each(|_| {
                    let mut rng = rng();
                    loop {
                        for _ in 0..4096 {
                            let key = generate_random_key(ranger.try_into().unwrap(), &mut rng);
                            let dec = decry_vig(&cipher_as, &key, &alphabet, &index_from_chars);
                            walk_the_plank(&dec, &key, &hoist_the_colours, &bounty_as, &tx);
                            captains_log.fetch_add(1, Ordering::Relaxed);
                        }
                        sleep(Duration::from_millis(111));
                        //sleep(Duration::from_millis(333));
                    }
                });
            },*/
            //Original Version Below !!
            /*Shipmates::JumbleWords => {
                let hoist_the_colours = load_path("tomes.as", &default_tome)?
                    .lines()
                    .next()
                    .unwrap_or("ABCDEFGHIJKLNMOPQRSTUVWXYZ")
                    .to_string();
                let alphabet: Vec<char> = hoist_the_colours.chars().collect();
                let index_from_chars = precomp_map(&alphabet);

                (0..get_thread_count).into_par_iter().for_each(|_| {
                    let mut rng = rng();
                    loop {
                        for _ in 0..4095 {
                            let key = generate_random_key(ranger.try_into().unwrap(), &mut rng);
                            let dec = decry_vig(&cipher_as, &key, &alphabet, &index_from_chars);
                            walk_the_plank(&dec, &key, &hoist_the_colours, &bounty_as, &tx);
                            captains_log.fetch_add(1, Ordering::Relaxed);
                        }
                        sleep(Duration::from_millis(111));
                        //sleep(Duration::from_millis(333));
                    }
                });
            },*/
            Shipmates::PlayScrabble => {
                let drink_the_rum = load_path("keys.as", &default_keys)?
                    .split_whitespace()
                    .next()
                    .unwrap_or("SHIPMAST")
                    .to_string();

                (0..get_thread_count).into_par_iter().for_each(|_| {
                    let mut rng = rng();
                    loop {
                        for _ in 0..4096 {
                            let seed = generate_random_key(ranger.try_into().unwrap(), &mut rng);
                            let (alphabet, hoist_the_colours) = generate_keyed_alphabet(&seed);
                            let index_from_chars = precomp_map(&alphabet);

                            let dec = decry_vig(&cipher_as, &drink_the_rum, &alphabet, &index_from_chars);
                            walk_the_plank(&dec, &drink_the_rum, &hoist_the_colours, &bounty_as, &tx);
                            captains_log.fetch_add(1, Ordering::Relaxed);
                        }

                        sleep(Duration::from_millis(111));
                        //sleep(Duration::from_millis(333));
                    }
                });
            },
            Shipmates::ReadDictionary => {
                let keys_as = load_path("keys.as", &default_keys)?
                    .split_whitespace()
                    .map(|s| s.to_uppercase())
                    .collect::<Vec<_>>();
                let tomes_as = load_path("tomes.as", &default_tome)?
                    .lines()
                    .map(|s| s.trim().to_uppercase())
                    .collect::<Vec<_>>();

                tomes_as.par_iter().for_each(|t_str| {
                    let alphabet: Vec<char> = t_str.chars().collect();
                    let index_from_chars = precomp_map(&alphabet);
                    for k in &keys_as {
                        let dec = decry_vig(&cipher_as, k, &alphabet, &index_from_chars);
                        walk_the_plank(&dec, k, t_str, &bounty_as, &tx);
                        captains_log.fetch_add(1, Ordering::Relaxed);
                    }
                });
            }
        }
        Ok(())
    })
}

fn decry_vig(cipher: &str, key: &str, alphabet: &[char], map: &[u8; 256]) -> String {
    let k_indicies: Vec<i32> = key.chars().map(|c| map[c as usize] as i32).collect();
    let mut res = String::with_capacity(cipher.len());

    for (i, c) in cipher.chars().enumerate() {
        if c.is_ascii_alphabetic() {
            let c_ix = map[c as usize] as i32;
            let k_ix = k_indicies[i % k_indicies.len()];
            res.push(alphabet[(c_ix - k_ix).rem_euclid(26) as usize]);
        } else { res.push(c); }
    }
    res
}

fn decry_vig_lazy(
    cipher: &str,
    key: &str,
    alphabet: &[char],
    map: &[u8; 256],
    limit: usize) -> String {
    let k_indicies: Vec<i32> = key.chars().map(|c| map[c as usize] as i32).collect();
    let mut res = String::with_capacity(limit);

    for (i, c) in cipher.chars().take(limit).enumerate() {
        if c.is_ascii_alphabetic() {
            let c_ix = map[c.to_ascii_uppercase() as usize] as i32;
            let k_ix = k_indicies[i % k_indicies.len()];
            res.push(alphabet[(c_ix - k_ix).rem_euclid(26) as usize]);
        } else { res.push(c); }
    }
    res
}


/*fn decry_auto(cipher: &str, key: &str, alphabet: &[char]) -> String {
    let mut index_from_chars = [0u8; 256];
    for (i, &c) in alphabet.iter().enumerate() { index_from_chars[c as usize] = i as u8; }

    let mut stream: Vec<usize> = key.chars().map(|c| index_from_chars[c as usize] as usize).collect();
    let mut res = String::with_capacity(cipher.len());
    let mut s_ix = 0;

    for c in cipher.chars() {
        if c.is_ascii_alphabetic() {
            let c_ix = index_from_chars[c as usize] as i32;
            let k_ix = stream[s_ix] as i32;
            let p_ix = (c_ix - k_ix).rem_euclid(26) as usize;
            let p_ch = alphabet[p_ix];
            res.push(p_ch);
            stream.push(p_ix);
            s_ix += 1;
        } else { res.push(c); }
    }
    res
}*/

fn precomp_map(alphabet: &[char]) -> [u8; 256] {
    let mut map = [0u8; 256];
    for (i, &c) in alphabet.iter().enumerate() { map[c as usize] = i as u8; }
    map
}

fn generate_random_key(len: usize, rng: &mut impl rand::Rng) -> String {
    //use rand::distributions::Alphanumeric;
    rng.sample_iter(&Alphabetic).take(len).map(char::from).collect::<String>().to_uppercase()
}

fn generate_keyed_alphabet(seed: &str) -> (Vec<char>, String) {
    let mut alphabet = Vec::with_capacity(26);
    let mut seen = [false; 26];
    for c in seed.chars() {
        let index = (c as u8).wrapping_sub(b'A') as usize;
        if index < 26 && !seen[index] {
            alphabet.push(c);
            seen[index] = true;
        }
    }
    for i in 0..26 {
        if !seen[i] { alphabet.push((b'A' + i as u8) as char); }
    }
    let s = alphabet.iter().collect();
    (alphabet, s)
}

/*fn finders_keepers(hits: &[&str]) -> Vec<String> {
    hits.iter()
        .map(|hits| format!("{}", hits))
        .collect()
}*/

//fn make_namefile_string(sub_dir_clone: &str, hits: &Vec<String>, key: &str, ts: &str)


fn i_spy_with_my_little_eye(
    cipher: &str, 
    bounty: &str, 
    alphabet: &[char], 
    map: &[u8; 256]) -> String {
    let c_bytes = cipher.as_bytes();
    let b_bytes = bounty.as_bytes();
    let mut mother_of_pearl = String::new();

    for i in 0..bounty.len() {
        let c_ix = map[c_bytes[i].to_ascii_uppercase() as usize] as i32;
        let p_ix = map[b_bytes[i].to_ascii_uppercase() as usize] as i32;
        
        let k_ix = (c_ix - p_ix).rem_euclid(26) as usize;
        mother_of_pearl.push(alphabet[k_ix]);
    }
    mother_of_pearl
}




fn walk_the_plank(
    dec: &str,
    key: &str,
    alpha: &str,
    bounty_as: &[String],
    tx: &mpsc::Sender<(String, String, String, Vec<String>)>) {
        let hits: Vec<String> = bounty_as
            .iter()
            .filter(|&w| dec.contains(w))
            .cloned()
            .collect();
        if !hits.is_empty() {
            let _ = tx.send((key.to_string(), alpha.to_string(), dec.to_string(), hits));
        }
    }

fn load_path(path: &str, default: &str) -> io::Result<String> {
    if Path::new(path).exists() {
        let mut s = String::new();
        File::open(path)?.read_to_string(&mut s)?;
        Ok(s)
    } else {
        fs::write(path, default)?;
        Ok(default.to_string())
    }
}
