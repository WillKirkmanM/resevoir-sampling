use rand::Rng;

pub fn reservoir_sample<I, T>(stream: I, k: usize) -> Vec<T>
where
    I: IntoIterator<Item = T>,
{
    let mut stream = stream.into_iter();
    let mut reservoir = Vec::with_capacity(k);
    let mut rng = rand::rng();

    // 1. Fill the reservoir with the first k items
    while reservoir.len() < k {
        if let Some(item) = stream.next() {
            reservoir.push(item);
        } else {
            // The stream was shorter than k, return what we have
            return reservoir;
        }
    }

    // 2. Process the remaining items
    // We use .enumerate() to track how many items we've seen beyond k.
    for (i, item) in stream.enumerate() {
        // The total number of items seen so far corresponds to:
        // k (initial fill) + i (loop index) + 1 (current item)
        let seen_count = k + i + 1;

        // Generate a random index between 0 and seen_count (exclusive)
        let j = rng.random_range(0..seen_count);

        // If the random index falls within the reservoir slots, swap it
        if j < k {
            reservoir[j] = item;
        }
    }

    reservoir
}

pub trait ReservoirSampling: Iterator + Sized {
    fn reservoir_sample(self, k: usize) -> Vec<Self::Item> {
        let mut reservoir = Vec::with_capacity(k);
        let mut rng = rand::rng();
        let mut stream = self;

        // Fill first k
        while reservoir.len() < k {
            if let Some(item) = stream.next() {
                reservoir.push(item);
            } else {
                return reservoir;
            }
        }

        // Process remainder
        for (i, item) in stream.enumerate() {
            let seen_count = k + i + 1;
            let j = rng.random_range(0..seen_count);
            if j < k {
                reservoir[j] = item;
            }
        }
        reservoir
    }
}

// Implement for all Iterators
impl<I: Iterator> ReservoirSampling for I {}

fn main() {
    // Example: Sampling 3 numbers from a stream of 0 to 19
    let stream = 0..20;
    let k = 3;

    let sample = reservoir_sample(stream, k);

    println!("Stream: 0..20");
    println!("Reservoir size (k): {}", k);
    println!("Sampled items: {:?}", sample);

    let sample = (0..100).reservoir_sample(5);
    println!("Sample: {:?}", sample);
    
    // Example with strings to prove generic capability
    let words = vec!["apple", "banana", "cherry", "date", "elderberry", "fig"];
    let word_sample = reservoir_sample(words, 2);
    println!("Word sample: {:?}", word_sample);
}