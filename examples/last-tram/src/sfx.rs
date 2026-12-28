//! Sound effect ids and their recipes.
use cinderblit::synth::*;

cinderblit::sounds!(
    Swing, Woosh, Punch, Smack, Ouch, Jump, Land, Thud, Slam, Step, Grab, Coin, Eat, Buy, Deny, Blip, Door, Bell, Glass, Crack, Clank, Whistle, Growl, Lose,
    Fanfare, Tram, Start,
);
impl S {
    /// how much pitch varies between plays
    pub fn vary(self) -> f32 {
        match self {
            S::Swing | S::Woosh | S::Punch | S::Smack | S::Step | S::Thud | S::Ouch | S::Clank | S::Crack => 0.1,
            S::Coin | S::Glass | S::Land => 0.05,
            _ => 0.0,
        }
    }
}

const LEAD: Patch = Patch::new(Wave::Pulse(0.25)).env(0.003, 0.14, 0.5, 0.1).filt(6500.0, 2000.0, 0.1).vib(10.0, 5.5).fx(0.0, 0.0);
const BRASS: Patch = Patch::new(Wave::Super(0.1)).env(0.012, 0.2, 0.7, 0.12).filt(2400.0, 2600.0, 0.2).fx(0.0, 0.0);
const BELL: Patch = Patch::new(Wave::Fm(3.5, 1.5)).env(0.001, 0.7, 0.0, 0.3).filt(9500.0, 0.0, 0.1).fx(0.0, 0.0);
const TICK: Patch = Patch::new(Wave::Pulse(0.5)).env(0.001, 0.04, 0.0, 0.02).filt(5000.0, 0.0, 0.1).fx(0.0, 0.0);

fn recipe(s: S) -> Sfx {
    use Wave::*;
    let n = Sfx::new;
    match s {
        S::Swing => n(0.14).noise(0.0, 0.11, 1100.0, 4200.0, 0.32, 18.0, false),
        S::Woosh => n(0.26).noise(0.0, 0.22, 500.0, 3400.0, 0.6, 11.0, false),
        S::Punch => n(0.16).sweep(Tri, 0.0, 0.09, 260.0, 80.0, 0.6, 18.0).noise(0.0, 0.06, 3600.0, 900.0, 0.6, 30.0, false),
        S::Smack => n(0.32).sweep(Tri, 0.0, 0.18, 320.0, 52.0, 0.8, 11.0).noise(0.0, 0.1, 5200.0, 700.0, 0.85, 20.0, false).drum(Drum::Kick, 0.0, 0.5).drum(Drum::Clap, 0.005, 0.3),
        S::Ouch => n(0.3).sweep(Pulse(0.5), 0.0, 0.2, 380.0, 150.0, 0.28, 9.0).sweep(Tri, 0.0, 0.12, 220.0, 70.0, 0.6, 14.0).noise(0.0, 0.08, 3000.0, 600.0, 0.6, 22.0, false),
        S::Jump => n(0.18).sweep(Pulse(0.25), 0.0, 0.14, 210.0, 520.0, 0.2, 8.0),
        S::Land => n(0.12).noise(0.0, 0.08, 900.0, 300.0, 0.5, 26.0, false),
        S::Thud => n(0.34).sweep(Sine, 0.0, 0.2, 130.0, 42.0, 0.9, 10.0).noise(0.0, 0.14, 1100.0, 240.0, 0.6, 16.0, false),
        S::Slam => n(0.9).sweep(Sine, 0.0, 0.6, 110.0, 30.0, 1.0, 4.0).noise(0.0, 0.5, 1800.0, 140.0, 0.9, 6.0, false).drum(Drum::Kick, 0.0, 0.9).rev(0.2),
        S::Step => n(0.06).noise(0.0, 0.04, 1100.0, 500.0, 0.12, 55.0, false),
        S::Grab => n(0.12).noise(0.0, 0.07, 1500.0, 2600.0, 0.3, 24.0, false).note(TICK, 0.03, 60.0, 0.03, 0.4, 0.0),
        S::Coin => run(n(0.4), BELL, 0.34, 0.0, &[(0.0, 88.0, 0.04), (0.06, 93.0, 0.16)]).rev(0.1),
        S::Eat => run(n(0.62), LEAD, 0.26, 0.0, &[(0.18, 72.0, 0.06), (0.26, 76.0, 0.06), (0.34, 79.0, 0.14)]).noise(0.0, 0.05, 2200.0, 1200.0, 0.5, 30.0, false).noise(0.09, 0.05, 2000.0, 1000.0, 0.5, 30.0, false).rev(0.1),
        S::Buy => run(n(0.7), BELL, 0.36, 0.0, &[(0.0, 84.0, 0.05), (0.07, 91.0, 0.05), (0.2, 96.0, 0.2)]).drum(Drum::Rim, 0.0, 0.6).noise(0.1, 0.1, 6000.0, 8000.0, 0.2, 18.0, true).rev(0.12),
        S::Deny => run(n(0.32), TICK, 0.5, 0.0, &[(0.0, 50.0, 0.07), (0.1, 45.0, 0.12)]).sweep(Pulse(0.5), 0.1, 0.16, 110.0, 96.0, 0.28, 8.0),
        S::Blip => n(0.06).note(TICK, 0.0, 79.0, 0.025, 0.45, 0.0),
        S::Door => n(0.4).noise(0.0, 0.2, 500.0, 300.0, 0.6, 9.0, false).drum(Drum::Tom(70.0), 0.12, 0.7),
        // over the shop door
        S::Bell => run(n(1.0), BELL, 0.3, 0.0, &[(0.0, 91.0, 0.1), (0.12, 96.0, 0.1), (0.2, 91.0, 0.2)]).rev(0.2),
        S::Glass => n(0.55).noise(0.0, 0.1, 7500.0, 3000.0, 0.7, 18.0, true).note(BELL, 0.02, 98.0, 0.05, 0.25, -0.2).note(BELL, 0.07, 103.0, 0.05, 0.2, 0.2).note(BELL, 0.13, 100.0, 0.05, 0.15, 0.0).rev(0.12),
        S::Crack => n(0.32).noise(0.0, 0.14, 2600.0, 500.0, 0.8, 15.0, false).drum(Drum::Rim, 0.0, 0.8).drum(Drum::Rim, 0.05, 0.5).sweep(Tri, 0.0, 0.1, 300.0, 90.0, 0.4, 14.0),
        S::Clank => n(0.4).note(Patch::new(Fm(2.76, 2.4)).env(0.001, 0.2, 0.0, 0.1).filt(9000.0, 0.0, 0.1), 0.0, 74.0, 0.1, 0.4, 0.0).noise(0.0, 0.05, 6000.0, 3000.0, 0.3, 36.0, true).rev(0.1),
        S::Whistle => n(0.9).sweep(Sine, 0.0, 0.16, 2100.0, 2300.0, 0.3, 2.0).sweep(Sine, 0.2, 0.5, 2200.0, 2350.0, 0.35, 2.0).noise(0.0, 0.7, 5000.0, 5000.0, 0.12, 2.0, true).rev(0.25),
        S::Growl => n(0.5).sweep(Saw, 0.0, 0.42, 82.0, 58.0, 0.5, 3.0).noise(0.0, 0.4, 500.0, 260.0, 0.6, 4.0, false),
        S::Lose => run(n(1.6), LEAD, 0.34, 0.0, &[(0.0, 69.0, 0.14), (0.18, 65.0, 0.14), (0.36, 62.0, 0.14), (0.56, 57.0, 0.5)]).rev(0.25),
        S::Fanfare => run(run(n(2.6), LEAD, 0.3, 0.0, &[(0.0, 67.0, 0.1), (0.12, 72.0, 0.1), (0.24, 76.0, 0.1), (0.36, 79.0, 0.3), (0.7, 76.0, 0.1), (0.82, 79.0, 0.1), (0.94, 84.0, 0.9)]), BRASS, 0.2, 0.0, &[(0.36, 60.0, 0.3), (0.36, 64.0, 0.3), (0.94, 60.0, 1.0), (0.94, 64.0, 1.0), (0.94, 67.0, 1.0)]).drum(Drum::Crash, 0.94, 0.4).rev(0.25),
        // ding ding, doors are closing
        S::Tram => run(n(2.2), BELL, 0.45, 0.0, &[(0.0, 81.0, 0.2), (0.28, 81.0, 0.8)]).noise(0.5, 1.4, 300.0, 700.0, 0.4, 1.2, false).rev(0.3),
        S::Start => run(n(1.0), LEAD, 0.3, 0.0, &[(0.0, 64.0, 0.07), (0.08, 69.0, 0.07), (0.16, 73.0, 0.07), (0.24, 76.0, 0.3)]).drum(Drum::Snare, 0.0, 0.6).drum(Drum::Crash, 0.24, 0.4).rev(0.2),
    }
}

/// All sounds in the order of `S`.
pub fn bank() -> Vec<Vec<[f32; 2]>> {
    cinderblit::synth::bank(ALL, recipe)
}
