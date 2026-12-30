use crate::{Note, Tone, Viseme, narrow};
use std::f64::consts::TAU;

/// A one-voice synth: plays one note at a time into any buffer the host hands it.
#[derive(Debug, Clone, PartialEq)]
pub struct Synth {
    sample_rate: f64,
    phases: [f64; 3],
    hz: f64,
    target_hz: f64,
    formants_hz: [f64; 2],
    age: f64,
    seconds: f64,
    gain: f64,
    tone: Tone,
    envelope: f32,
    mouth: Viseme,
}

impl Synth {
    /// A silent synth at a sample rate.
    #[must_use]
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate: f64::from(sample_rate),
            phases: [0.0; 3],
            hz: 390.0,
            target_hz: 390.0,
            formants_hz: [780.0, 1480.0],
            age: 99.0,
            seconds: 0.055,
            gain: 0.22,
            tone: Tone::Voiced,
            envelope: 0.0,
            mouth: Viseme::new(0.85, 0.25, 0.2),
        }
    }

    /// Starts a note, cutting off the one playing; the phases run on.
    pub fn play(&mut self, note: &Note) {
        self.tone = note.tone;
        self.hz = f64::from(note.start_hz);
        self.target_hz = f64::from(note.end_hz);
        self.formants_hz = note.formants_hz.map(f64::from);
        self.age = 0.0;
        self.seconds = f64::from(note.seconds);
        self.gain = f64::from(note.gain);
        self.mouth = note.mouth;
    }

    /// Fills `out` with the next samples: silence at a sample rate that is not finite and positive.
    pub fn render(&mut self, out: &mut [f32]) {
        if !(self.sample_rate.is_finite() && self.sample_rate > 0.0) {
            out.fill(0.0);
            return;
        }
        let dt = 1.0 / self.sample_rate;
        let mut peak: f64 = 0.0;
        for sample in out {
            let amp = self.envelope(dt);
            *sample = narrow(self.next(amp, dt));
            peak = peak.max(amp);
        }
        self.envelope = narrow(peak);
    }

    /// The mouth for the last block rendered.
    #[must_use]
    pub fn viseme(&self) -> Viseme {
        let open = (self.envelope * self.mouth.open * 1.45).min(1.0);
        if open < 0.02 {
            return Viseme::default();
        }
        Viseme { open, ..self.mouth }
    }

    fn envelope(&mut self, dt: f64) -> f64 {
        self.age += dt;
        self.hz += (self.target_hz - self.hz) * (dt * 42.0).min(1.0);
        let (t, length) = (self.age, self.seconds);
        if length > 0.0 {
            let attack = (t / 0.008).min(1.0);
            let release = (1.0 - ((t - length * 0.42) / (length * 0.58)).max(0.0)).max(0.0);
            attack * release * release
        } else {
            0.0
        }
    }

    fn next(&mut self, amp: f64, dt: f64) -> f64 {
        if amp <= 0.0005 {
            return 0.0;
        }
        let [p1, p2, p3] = &mut self.phases;
        *p1 += TAU * self.hz * dt;
        *p2 += TAU * self.formants_hz[0] * dt;
        *p3 += TAU * self.formants_hz[1] * dt;
        let sample = match self.tone {
            Tone::Chime => p1.sin() * 0.72 + (*p1 * 2.0).sin() * 0.22 + (*p1 * 3.0).sin() * 0.06,
            Tone::Voiced => {
                let glottal = p1.sin() + 0.35 * (*p1 * 2.0).sin();
                let f1 = p2.sin() * 0.52;
                let f2 = p3.sin() * 0.20;
                glottal * 0.55 + f1 * (0.65 + 0.35 * glottal) + f2 * (0.5 + 0.5 * glottal)
            }
        };
        (sample * amp * self.gain * 1.25).tanh()
    }
}

#[cfg(test)]
mod tests {
    mod property_synth;
}
