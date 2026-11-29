//! ST-9: host behaviour the conformance kit does not drive.

use tube_channel::TubeChannel;
use openplugin::prelude::*;

fn stereo(frames: usize, value: f32) -> Vec<Vec<f32>> {
    vec![vec![value; frames]; 2]
}

fn run(plugin: &mut TubeChannel, buffers: &mut [Vec<f32>], frames: usize) {
    let mut io: Vec<&mut [f32]> = buffers.iter_mut().map(|c| c.as_mut_slice()).collect();
    plugin.process(&mut io, frames);
}

fn finite(buffers: &[Vec<f32>]) -> bool {
    buffers.iter().flatten().all(|s| s.is_finite())
}

#[test]
fn process_before_prepare_is_defined() {
    let mut plugin = TubeChannel::default();
    let mut buffers = stereo(64, 0.5);
    run(&mut plugin, &mut buffers, 64);
    assert!(finite(&buffers));
}

#[test]
fn a_rate_change_without_a_reset_keeps_working() {
    let mut plugin = TubeChannel::default();
    plugin.prepare(44100.0, 512, 2);
    run(&mut plugin, &mut stereo(512, 0.25), 512);
    plugin.prepare(96000.0, 512, 2); // a device switch: no reset in between
    for _ in 0..200 {
        let mut buffers = stereo(512, 0.25);
        run(&mut plugin, &mut buffers, 512);
        assert!(finite(&buffers));
    }
}

#[test]
fn every_frame_count_up_to_the_buffer_length_works() {
    let mut plugin = TubeChannel::default();
    plugin.prepare(48000.0, 512, 2);
    for frames in [1usize, 2, 3, 7, 64, 333, 511, 512] {
        let mut buffers = stereo(512, 0.1);
        run(&mut plugin, &mut buffers, frames);
        assert!(finite(&buffers), "frames = {frames}");
    }
}

/// Pro Tools sends every knob move, and an Audio Unit host every timed change, as a plain event in
/// the host's 0..1 space. It must land as that travel, not as a value in the parameter's units.
#[test]
fn a_live_knob_move_from_the_shells_lands_at_the_host_value() {
    use openplugin::core::HostSpace;
    use openplugin::host::block::{OpEvent, OpProcess, EVENT_PARAM_PLAIN};
    use openplugin::host::shell;
    use tube_channel::{idx, PARAMS};

    let i = idx::OUTPUT_TRIM;
    let want = PARAMS[i].to_host(HostSpace::SHELLS, PARAMS[i].from_host(HostSpace::SHELLS, 0.25));
    let instance = shell::create::<TubeChannel>(48_000.0, 64, 2);
    assert!(!instance.is_null());
    let input = [0.0f32; 16];
    let (mut l, mut r) = ([0.0f32; 16], [0.0f32; 16]);
    let (ins, outs) = ([input.as_ptr(), input.as_ptr()], [l.as_mut_ptr(), r.as_mut_ptr()]);
    let events = [OpEvent { kind: EVENT_PARAM_PLAIN, index: i as u32, value: 0.25, ..OpEvent::default() }];
    let args = OpProcess {
        struct_size: std::mem::size_of::<OpProcess>() as u32,
        frames: 16,
        inputs: ins.as_ptr(),
        input_channels: 2,
        output_channels: 2,
        outputs: outs.as_ptr(),
        sidechain: std::ptr::null(),
        sidechain_channels: 0,
        event_count: 1,
        events: events.as_ptr(),
        transport: std::ptr::null(),
    };
    unsafe {
        assert_eq!(shell::process_events(instance, &args), 1);
        let got = shell::get_plain(instance, i as u32);
        shell::destroy(instance);
        assert!((got - want).abs() < 1e-4, "Output trim reads {got} after the host sent 0.25 (expected {want})");
    }
}
