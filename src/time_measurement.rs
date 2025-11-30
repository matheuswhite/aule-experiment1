use microbit as mb;

pub struct TimeMeasurement {
    timer: mb::pac::TIMER0,
}

impl TimeMeasurement {
    pub fn new(timer: mb::pac::TIMER0) -> Self {
        #[cfg(feature = "v2")]
        timer.prescaler.write(|w| unsafe { w.prescaler().bits(6) });
        #[cfg(feature = "v1")]
        timer.prescaler.write(|w| unsafe { w.prescaler().bits(4) });
        timer.mode.write(|w| w.mode().timer());
        timer.bitmode.write(|w| w.bitmode()._32bit());

        timer.tasks_clear.write(|w| unsafe { w.bits(1) });
        timer.tasks_start.write(|w| unsafe { w.bits(1) });

        let obj = Self { timer };
        obj.start();
        obj
    }

    pub fn run<T>(&self, f: impl FnOnce() -> T) -> (u32, T) {
        self.start();
        let t = f();
        (self.stop(), t)
    }

    fn start(&self) {
        self.timer.tasks_capture[0].write(|w| unsafe { w.bits(1) });
    }

    fn stop(&self) -> u32 {
        self.timer.tasks_capture[1].write(|w| unsafe { w.bits(1) });
        let start = self.timer.cc[0].read().bits();
        let end = self.timer.cc[1].read().bits();

        if end >= start {
            end - start
        } else {
            // Overflow: contador deu wrap around
            (0xFFFF_FFFF - start) + end + 1
        }
    }
}
