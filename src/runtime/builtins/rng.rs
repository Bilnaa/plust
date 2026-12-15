// Générateur pseudo-aléatoire xorshift64 sans biais de modulo pour `roll(n)`.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::error::{PlustResult, RuntimeError};

// Compteur atomique pour différencier deux interpréteurs créés dans la même nanoseconde.
static RNG_COUNTER: AtomicU64 = AtomicU64::new(1);

// Générateur xorshift64 sans dépendance externe, seedé une fois depuis `SystemTime`.
#[derive(Debug, Clone)]
pub struct Rng {
    state: u64,
}

impl Rng {
    // Graine de secours : constante arbitraire (rien de cryptographique, juste non nulle
    // pour satisfaire l'invariant xorshift64) utilisée quand l'horloge système est
    // indisponible ou quand une graine donnée vaut 0.
    const FALLBACK_SEED: u64 = 0x9e37_79b9_7f4a_7c15;

    pub fn from_system_time() -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(Self::FALLBACK_SEED);
        // Le compteur évite que deux Rng créés dans la même nanoseconde partagent
        // la même graine (donc la même suite de dés).
        let salt = RNG_COUNTER.fetch_add(1, Ordering::Relaxed);
        let seed = nanos ^ salt.wrapping_mul(Self::FALLBACK_SEED);
        Self::from_seed(seed)
    }

    pub fn from_seed(seed: u64) -> Self {
        // xorshift64 exige un état non nul (0 resterait bloqué à 0).
        Self {
            state: if seed == 0 { Self::FALLBACK_SEED } else { seed },
        }
    }

    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        // Triplets de décalages standard de xorshift64 (Marsaglia) : période 2^64 - 1.
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn roll(&mut self, sides: i64, line: usize, column: usize) -> PlustResult<i64> {
        if sides < 1 {
            return Err(RuntimeError::new(
                format!("roll expects an integer >= 1, got {sides}"),
                line,
                column,
            ));
        }
        // Échantillonnage par rejet sans biais de modulo : xorshift64 parcourt uniformément
        // `1..=u64::MAX`, donc on n'accepte que `sample <= limit` où `limit` est le plus grand
        // multiple de `n` <= `u64::MAX` (chaque reste apparaît exactement `limit / n` fois).
        let n = sides as u64;
        let limit = u64::MAX - (u64::MAX % n);
        loop {
            let sample = self.next_u64();
            if sample <= limit {
                return Ok((sample % n) as i64 + 1);
            }
        }
    }
}
