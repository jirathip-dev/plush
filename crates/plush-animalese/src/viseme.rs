use crate::narrow;

/// A mouth shape: how open, how round, how wide a smile.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Viseme {
    pub open: f32,
    pub round: f32,
    pub smile: f32,
}

impl Viseme {
    pub(crate) const fn new(open: f32, round: f32, smile: f32) -> Self {
        Self { open, round, smile }
    }
}

/// The mouth a block of any speech makes: its loudness, its low share and its zero crossings.
#[must_use]
pub fn viseme_of(samples: &[f32], sample_rate: f32) -> Viseme {
    let Some(&first) = samples.first() else {
        return Viseme::default();
    };
    let alpha =
        narrow(2.0 * std::f64::consts::PI * 580.0 / f64::from(sample_rate).max(8000.0)).min(1.0);
    let (mut all, mut low, mut lp, mut prev, mut crossings) =
        (0.0_f32, 0.0_f32, 0.0_f32, first, 0_u32);
    for &x in samples {
        all += x * x;
        lp += alpha * (x - lp);
        low += lp * lp;
        if (x >= 0.0) != (prev >= 0.0) {
            crossings += 1;
        }
        prev = x;
    }
    let n = narrow(f64::from(u32::try_from(samples.len()).unwrap_or(u32::MAX)));
    let rms = (all / n).sqrt();
    let open = ((rms - 0.008) * 6.8).clamp(0.0, 1.0);
    if open <= 0.02 {
        return Viseme::default();
    }
    let low_share = (low / all.max(1e-7)).sqrt().min(1.0);
    let zcr = narrow(f64::from(crossings)) / n;
    let round = ((low_share - 0.42) * 2.2).clamp(0.0, 1.0);
    let smile = ((zcr - 0.05) * 6.0 - round * 0.45).clamp(-0.3, 1.0);
    Viseme { open, round, smile }
}

#[cfg(test)]
mod tests {
    mod property_viseme;
}
