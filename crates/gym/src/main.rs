mod course;
mod es;

use pitterpat_core::policy::Policy;
use pitterpat_core::sim::Body;
use pitterpat_core::species::Species;
use std::path::PathBuf;

fn main() {
    let mut args = std::env::args().skip(1);
    let who = args.next().unwrap_or_else(|| "all".into());
    let generations: usize = args.next().and_then(|a| a.parse().ok()).unwrap_or(600);
    let out = PathBuf::from("assets/gaits");
    let curves = PathBuf::from("target/curves");
    for folder in [&out, &curves] {
        std::fs::create_dir_all(folder).expect("run it from the top of the repo");
    }
    let picks: Vec<Species> = if who == "all" {
        Species::ALL.to_vec()
    } else {
        who.split(',').map(|w| Species::from_id(w).unwrap_or_else(|| panic!("unknown animal {w}"))).collect()
    };
    for species in picks {
        let body = Body::new(&species.blueprint());
        let mut curve = String::from("generation,score,distance_error,falls\n");
        let start = std::time::Instant::now();
        let snapshots = [0, generations / 20, generations / 6, generations / 2];
        let best = es::train(&body, generations, species.index() as u64 + 1, |g, policy: &Policy, report| {
            curve.push_str(&format!("{g},{:.4},{:.4},{:.3}\n", report.score, report.tracking, report.falls));
            if g % 25 == 0 || g + 1 == generations {
                println!(
                    "{:9} gen {g:4}  score {:.3}  tracking error {:.3}  falls {:.0}%  {:.0?}",
                    species.id(),
                    report.score,
                    report.tracking,
                    report.falls * 100.0,
                    start.elapsed()
                );
            }
            if let Some(i) = snapshots.iter().position(|s| *s == g) {
                let name = format!("{}.stage{i}.gait", species.id());
                std::fs::write(out.join(name), policy.encode()).expect("snapshot saved");
            }
        });
        std::fs::write(out.join(format!("{}.gait", species.id())), best.encode()).expect("gait saved");
        std::fs::write(curves.join(format!("{}.csv", species.id())), curve).expect("curve saved");
    }
}
