use libm::sqrtf;

#[derive(Default)]
pub struct Statistics {
    mean: f32,
    m2: f32,
    count: usize,
}

impl Statistics {
    // Welford's online algorithm
    pub fn record(&mut self, value: u32) {
        let value = value as f32;

        self.count += 1;
        let delta = value - self.mean;
        self.mean += delta / self.count as f32;
        let delta2 = value - self.mean;
        self.m2 += delta * delta2;
    }

    pub fn mean(&self) -> f32 {
        self.mean
    }

    pub fn variance(&self) -> f32 {
        if self.count < 2 {
            0.0
        } else {
            self.m2 / (self.count as f32 - 1.0)
        }
    }
    pub fn stddev(&self) -> f32 {
        sqrtf(self.variance())
    }
}
