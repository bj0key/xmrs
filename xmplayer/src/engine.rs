use std::{
    hint::spin_loop,
    sync::{
        Arc,
        atomic::{
            AtomicBool,
            Ordering::{Acquire, Release},
        },
    },
};

use tinyaudio::prelude::*;
use xmparse::Xm;

use crate::sample::SampleCache;

pub struct Engine {
    device: OutputDevice,
    state: Arc<SharedState>,
}

impl Engine {
    pub fn from_xm(xm: Xm) -> Self {
        let params = OutputDeviceParameters {
            sample_rate: 44100,
            channels_count: 1,
            channel_sample_count: 4410,
        };

        let state = SharedState::from_xm(xm).into();
        let device = run_output_device(params, device_callback(Arc::clone(&state))).unwrap();

        Engine { device, state }
    }

    pub fn close_device(&mut self) {
        self.device.close();
    }

    pub fn wait_for_completion(&self) {
        while !self.state.is_done.load(Acquire) {
            spin_loop();
        }
    }
}

struct SharedState {
    is_done: AtomicBool,
    xm: Xm,
    sample_cache: Arc<SampleCache>,
    // channels: Vec<Channel>,
}

impl SharedState {
    fn from_xm(xm: Xm) -> Self {
        Self {
            is_done: false.into(),
            sample_cache: SampleCache::from_xm(&xm).into(),
            xm,
            // xm.header.channels.into(),
        }
    }
}

struct SamplePlayer {
    samples: Arc<SampleCache>,
    pub instrument: usize,
    pub sample: usize,
    pub speed: f32,
    progress: f32,
}

impl SamplePlayer {
    fn from_state(state: &SharedState) -> Self {
        Self {
            samples: Arc::clone(&state.sample_cache),
            instrument: 0,
            sample: 0,
            speed: 1.0 / 44100.0,
            progress: 0.0,
        }
    }

    fn reset(&mut self) {
        self.progress = 0.0;
    }

    fn finished(&self) -> bool {
        self.progress >= 1.0 || self.samples.get(self.instrument, self.sample).is_none()
    }

    fn next(&mut self) -> f32 {
        if self.finished() {
            // println!("Finished!");
            return 0.0;
        }
        let Some(sample) = self.samples.get(self.instrument, self.sample) else {
            println!("Invalid sample: {} {}", self.instrument, self.sample);
            self.progress = 1.0;
            return 0.0;
        };

        let location = self.progress * (sample.len() - 1) as f32;
        let lower = sample[location.floor() as usize];
        let upper = sample[location.ceil() as usize];

        let lerp = location.fract();

        let result = (lower * (1.0 - lerp)) + (upper * lerp);

        self.progress += self.speed;

        // println!("{result}");
        result
    }
}

fn device_callback(state: Arc<SharedState>) -> impl FnMut(&mut [f32]) + Send + 'static {
    let mut inst = 0;
    let mut sample = 0;
    let mut player = SamplePlayer::from_state(&state);

    player.speed *= 2.0;

    move |buf| {
        if state.is_done.load(Acquire) {
            return;
        }

        for b in buf {
            *b = player.next()
        }

        if player.finished() {
            println!("Switching sample");
            sample += 1;
            if state.xm.insts[inst].samples.len() <= sample {
                println!("Switching inst");
                sample = 0;
                inst += 1;
                while state
                    .xm
                    .insts
                    .get(inst)
                    .is_some_and(|i| i.samples.is_empty())
                {
                    println!("Skipping empty instrument");
                    inst += 1;
                }

                if state.xm.insts.len() == inst {
                    println!("Reached end of instruments!");
                    state.is_done.store(true, Release);
                }
            }
            player.sample = sample;
            player.instrument = inst;
            player.reset();
        }
    }
}
