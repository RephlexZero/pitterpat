const BUDGET: f64 = 9.0;
const BLURRIEST: f32 = 0.45;
const SETTLE: f64 = 300.0;
const RECENT: f64 = 250.0;
const WARM_UP: u32 = 12;

#[derive(Clone, Copy, Debug)]
struct Cost {
    actor: u32,
    drawn: u32,
    took: f64,
    at: f64,
}

#[derive(Clone, Debug)]
pub struct Pace {
    pub sharp: f32,
    costs: Vec<Cost>,
    settled: f64,
}

impl Default for Pace {
    fn default() -> Self {
        Pace { sharp: 1.0, costs: Vec::new(), settled: 0.0 }
    }
}

impl Pace {
    pub fn took(&mut self, actor: u32, now: f64, took: f64) {
        self.costs.retain(|c| now - c.at < RECENT);
        match self.costs.iter_mut().find(|c| c.actor == actor) {
            Some(c) => {
                c.took += (took - c.took) * 0.12;
                c.at = now;
                c.drawn += 1;
            }
            None => self.costs.push(Cost { actor, drawn: 1, took, at: now }),
        }
        if self.costs.iter().any(|c| c.drawn < WARM_UP) || now - self.settled < SETTLE {
            return;
        }
        let whole: f64 = self.costs.iter().map(|c| c.took).sum();
        let fits = (BUDGET / whole.max(0.01)).sqrt() as f32;
        let aim = if whole > BUDGET * 1.2 {
            self.sharp * fits.max(0.6)
        } else if fits > 1.3 {
            self.sharp * 1.15
        } else {
            return;
        };
        let aim = aim.clamp(BLURRIEST, 1.0);
        let change = f64::from(aim / self.sharp);
        self.costs.iter_mut().for_each(|c| c.took *= change * change);
        self.sharp = aim;
        self.settled = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(pace: &mut Pace, actors: u32, full: f64, from: f64) -> f64 {
        for i in 0..600 {
            for actor in 0..actors {
                let took = full * f64::from(pace.sharp * pace.sharp);
                pace.took(actor, from + f64::from(i) * 16.7, took);
            }
        }
        f64::from(actors) * full * f64::from(pace.sharp * pace.sharp)
    }

    #[test]
    fn quick_devices_stay_sharp() {
        let mut pace = Pace::default();
        run(&mut pace, 1, 4.0, 0.0);
        assert_eq!(pace.sharp, 1.0);
    }

    #[test]
    fn slow_devices_settle_inside_the_budget_and_recover() {
        let mut pace = Pace::default();
        assert!(run(&mut pace, 3, 10.0, 0.0) <= BUDGET * 1.2);
        assert!(pace.sharp > BLURRIEST);
        run(&mut pace, 3, 1.0, 20_000.0);
        assert_eq!(pace.sharp, 1.0);
    }

    #[test]
    fn it_never_hunts_back_and_forth() {
        for full in [6.0, 9.0, 12.0, 17.0, 26.0] {
            let mut pace = Pace::default();
            run(&mut pace, 1, full, 0.0);
            let settled = pace.sharp;
            run(&mut pace, 1, full, 20_000.0);
            assert_eq!(pace.sharp, settled, "{full} ms");
        }
    }
}
