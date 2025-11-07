use reqwest::blocking::{get, Client};
use std::sync::{Arc, Mutex};
use std::thread;
use std::{env, fs::File, io::Write};

fn main() {
    let mut args = env::args().skip(1);

    let url = match args.next() {
        Some(u) => u,
        None => {
            eprintln!("Usage : downloader <URL> <output>");
            return;
        }
    };

    let url = Arc::new(url.to_string());

    let output = args.next().unwrap_or_else(|| "output.bin".into());

    let threads: usize = args.next().and_then(|s| s.parse().ok()).unwrap_or(4);
    println!("threads {}", threads);

    println!("downloading");

    let client = Client::new();

    let head = client.get(&*url).send().expect("head request failed");
    let size = head
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<u64>().ok())
        .expect("couldnt not determine file size");

    println!("the file size is {}", size);

    let chunk_size = (size + threads as u64 - 1) / threads as u64;
    println!("chunk size {}", chunk_size);

    let chunks: Arc<Mutex<Vec<Option<Vec<u8>>>>> = Arc::new(Mutex::new(vec![None; threads]));

    let mut handles = Vec::new();

    for i in 0..threads {
        let start = i as u64 * chunk_size;
        let end = std::cmp::min(start + chunk_size - 1, size - 1);
        let url = Arc::clone(&url);
        let client = client.clone();
        let thread_id = i;
        let chunks = Arc::clone(&chunks);

        let handle = thread::spawn(move || {
            let range_header = format!("bytes={}-{}", start, end);

            let response = client
                .get(&*url)
                .header("Range", range_header)
                .send()
                .unwrap();
            let bytes = response.bytes().unwrap();

            println!("thread {} downloaded {} bytes", thread_id, bytes.len());

            let mut lock = chunks.lock().unwrap(); // confusing part so we have to lock the chunk
                                                   // to access the inside vector, and to access
                                                   // that inside vector again, we have to use some
            lock[thread_id] = Some(bytes.to_vec());
        });

        handles.push(handle);
    }
    for h in handles {
        h.join().unwrap();
    }

    let chunks = Arc::try_unwrap(chunks).unwrap().into_inner().unwrap();

    let mut file = File::create(&output).expect("couldnt create the file");

    for chunk in chunks.into_iter().flatten() {
        // intoiter makes the chunks into iterable and then
        // flatten removes the none part, so its a
        // contiunous buffer of chunks
        file.write_all(&chunk).expect("couldnt write to file");
    }

    let response = get(&*url).expect("failed to read the url");
    let bytes = response.bytes().expect("couldnt read bytes");

    let mut file = File::create(&output).expect("coudlnt create file");
    file.write_all(&bytes).expect("couldnt write to the file");
    println!("done");
}
