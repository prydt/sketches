use rand::RngCore;
use std::sync::{Mutex, OnceLock};
use std::time::{SystemTime, UNIX_EPOCH};

static STATE: OnceLock<Mutex<State>> = OnceLock::new();

struct State {
    last_timestamp: u64,
    counter: u16,
}

pub fn generate_uuid7() -> anyhow::Result<u128> {
    let mut rng = rand::rng();

    // This state is required for monotonicity.
    let state_mutex = STATE.get_or_init(|| {
        Mutex::new(State {
            last_timestamp: 0,
            counter: 0,
        })
    });

    let mut state = state_mutex
        .lock()
        .map_err(|_| anyhow::anyhow!("UUID state mutex is poisoned"))?;

    // 48 bits
    let now = SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis() as u64;

    let current_ts = now & 0xFFFF_FFFF_FFFF;

    if current_ts > state.last_timestamp {
        state.last_timestamp = current_ts;
        state.counter = 0;
    } else {
        // Clock hasn't moved, moved backwards, or we are overflowing.
        if state.counter >= 0xFFF {
            // Counter overflow: Increment timestamp (clock drift) to preserve monotonicity
            state.last_timestamp += 1;
            state.counter = 0;
        } else {
            state.counter += 1;
        }
    }

    let unix_ts_ms = state.last_timestamp;
    let monotonic_counter = state.counter;

    // Drop the lock
    drop(state);

    // 4 bits
    let ver = 0b0111;

    // 12 bits
    let rand_a = monotonic_counter;

    // 2 bits
    let var = 0b10;

    // 62 bits
    let rand_b = rng.next_u64() & 0x3FFF_FFFF_FFFF_FFFF;

    Ok(((unix_ts_ms as u128) << 80)
        | ((ver as u128) << 76)
        | ((rand_a as u128) << 64)
        | ((var as u128) << 62)
        | (rand_b as u128))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_uuid7_structure() {
        let uuid = generate_uuid7().expect("Failed to generate UUID");

        // Check Version (bits 79-76 should be 0111 = 7)
        let ver = (uuid >> 76) & 0xF;
        assert_eq!(ver, 7, "Version should be 7");

        // Check Variant (bits 63-62 should be 10 = 2)
        let var = (uuid >> 62) & 0x3;
        assert_eq!(var, 2, "Variant should be 2 (0b10)");
    }

    #[test]
    fn test_uuid7_monotonicity() {
        let mut prev = generate_uuid7().unwrap();
        for _ in 0..1000 {
            let curr = generate_uuid7().unwrap();
            assert!(curr > prev, "UUIDs should be strictly increasing");
            prev = curr;
        }
    }

    #[test]
    fn test_high_throughput() {
        // This test generates enough UUIDs to force a counter overflow
        // and verifies that the generator handles it gracefully (clock drift)
        // without returning an error.
        let count = 10_000;
        let mut prev = 0;

        for i in 0..count {
            let curr = generate_uuid7().expect("Should not fail under high load");
            if i > 0 {
                assert!(
                    curr > prev,
                    "UUIDs must be monotonic even during overflow/drift"
                );
            }
            prev = curr;
        }
    }
}
