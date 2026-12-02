#![no_std]

extern crate alloc;

mod game;
mod godot46;
mod settings;

use alloc::format;
use asr::{
    async_main,
    future::next_tick,
    time::Duration,
    timer::{self, TimerState},
    Process,
};

use crate::{
    game::{check_splits, should_reset, should_start, GameSnapshot, MonomoonGame},
    settings::{Settings, ALL_SPLITS},
};

async_main!(stable);
asr::panic_handler!();

#[cfg(target_family = "wasm")]
#[global_allocator]
static ALLOCATOR: dlmalloc::GlobalDlmalloc = dlmalloc::GlobalDlmalloc;

async fn main() {
    let mut settings = Settings::register();
    asr::set_tick_rate(60.0);

    loop {
        let process = Process::wait_attach("MONOMOON.exe").await;
        asr::print_message("Attached to MONOMOON.exe");

        process
            .until_closes(async {
                let mut game = MonomoonGame::wait_locate(&process, &mut settings).await;
                let mut prev: Option<GameSnapshot> = None;
                let mut triggered_splits: u64 = 0;

                loop {
                    settings.update();

                    let Some(curr) = game.read_snapshot(&process) else {
                        next_tick().await;
                        continue;
                    };

                    match timer::state() {
                        TimerState::NotRunning => {
                            triggered_splits = 0;
                            if settings.auto_start {
                                if let Some(p) = prev.as_ref() {
                                    if should_start(p, &curr) {
                                        asr::print_message("Start run (New Game moon control gained)");
                                        timer::start();
                                        timer::pause_game_time();
                                        timer::set_game_time(Duration::milliseconds(curr.game_time_ms));
                                    }
                                }
                            }
                        }
                        TimerState::Running | TimerState::Paused => {
                            if curr.in_live_gameplay() {
                                timer::pause_game_time();
                                timer::set_game_time(Duration::milliseconds(curr.game_time_ms));
                            }

                            if settings.auto_reset
                                && prev.as_ref().is_some_and(|p| should_reset(p, &curr))
                            {
                                asr::print_message("Reset run (New Game intro started)");
                                timer::reset();
                                triggered_splits = 0;
                            } else if let Some(p) = prev.as_ref() {
                                let newly_fired = check_splits(
                                    p,
                                    &curr,
                                    settings.enabled_splits,
                                    triggered_splits,
                                );
                                if newly_fired != 0 {
                                    for split in ALL_SPLITS {
                                        let bit = split.id.bit();
                                        if (newly_fired & bit) != 0 {
                                            triggered_splits |= bit;
                                            asr::print_message(&format!("Split: {}", split.key));
                                            timer::split();
                                        }
                                    }
                                }
                            }
                        }
                        _ => {}
                    }

                    prev = Some(curr);
                    next_tick().await;
                }
            })
            .await;

        asr::print_message("MONOMOON.exe closed");
    }
}
