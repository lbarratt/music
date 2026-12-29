//! Opt-in studio test. The CLI child owns the macOS main thread for VST3.
//! Keep this out of the hermetic suite as the studio plug-ins are licensed.
use crate::wire::{self, reply::Result as Reply, request::Command};
use music_audio::{Stereo, read_wav};
use prost::Message as _;
use std::{
    env,
    io::{BufRead, BufReader},
    net::TcpStream,
    path::Path,
    process::{Child, Command as Process, Stdio},
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, client::IntoClientRequest};

const MANIFEST: &str = "performances/archie-chains.json";

struct Host(Child);

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

struct Client(WebSocket<TcpStream>);

fn cli(root: &Path) -> Process {
    let binary = match (env::var_os("TEST_SRCDIR"), env::var_os("TEST_WORKSPACE")) {
        (Some(dir), Some(workspace)) => std::path::PathBuf::from(dir).join(workspace).join("music"),
        _ => root.join("bazel-bin/music"),
    };

    let mut command = Process::new(binary);
    command.current_dir(root);

    command
}

fn offline(root: &Path, performance: u32, chain: u32) -> Vec<Stereo> {
    let temp = tempfile::tempdir().unwrap();
    let out = temp.path().join("render");

    let result = cli(root)
        .args(["--json", "synth", "chain", MANIFEST])
        .arg(&out)
        .args([
            "--performance",
            &performance.to_string(),
            "--chain",
            &chain.to_string(),
        ])
        .output()
        .unwrap();

    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&result.stdout).unwrap();
    assert_eq!(report["recall_peak_delta"], 0.0);

    read_wav(&out.join("chain.wav")).unwrap().1
}

impl Client {
    fn connect(root: &Path, takes: &Path, auditions: &[String]) -> (Host, Self) {
        let child = cli(root)
            .args(["synth", "bridge", MANIFEST, "--takes"])
            .arg(takes)
            .args(auditions)
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();

        let mut host = Host(child);
        let lines = BufReader::new(host.0.stderr.as_mut().unwrap()).lines();

        let url = lines
            .map_while(Result::ok)
            .find_map(|s| s.strip_prefix("VST3 player  ").map(str::to_owned))
            .unwrap();

        let (port, _) = url
            .strip_prefix("http://127.0.0.1:")
            .unwrap()
            .split_once('/')
            .unwrap();
        let address = format!("127.0.0.1:{}", port.parse::<u16>().unwrap());
        let stream = TcpStream::connect(&address).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream
            .set_write_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream.set_nodelay(true).unwrap();

        let mut request = format!(
            "{}music.v1.Player/Exchange",
            url.replacen("http:", "ws:", 1)
        )
        .into_client_request()
        .unwrap();

        request
            .headers_mut()
            .insert("Origin", format!("http://{address}").parse().unwrap());
        request.headers_mut().insert(
            "Sec-WebSocket-Protocol",
            "connectrpc.1+proto".parse().unwrap(),
        );

        let (mut socket, _) = tungstenite::client(request, stream).unwrap();
        socket.send(Message::text("M[]")).unwrap();

        (host, Self(socket))
    }

    fn request(&mut self, command: Command) -> Reply {
        let mut bytes = vec![b'B'];
        wire::Request {
            command: Some(command),
        }
        .encode(&mut bytes)
        .unwrap();
        self.0.send(Message::binary(bytes)).unwrap();

        loop {
            match self.0.read().unwrap() {
                Message::Text(s) if s.starts_with('M') => continue,
                Message::Binary(data) if data.first() == Some(&b'B') => {
                    return wire::Reply::decode(&data[1..]).unwrap().result.unwrap();
                }
                other => panic!("Unexpected Connect message {other:?}"),
            }
        }
    }

    fn start(&mut self, options: wire::Start) -> wire::Started {
        let reply = self.request(Command::Start(options));

        let Reply::Started(started) = reply else {
            panic!("{reply:?}");
        };

        started
    }

    fn pull(&mut self, session: u64) -> Vec<Stereo> {
        let reply = self.request(Command::Pull(wire::Session { session }));

        let Reply::Audio(audio) = reply else {
            panic!("{reply:?}");
        };

        let (frames, tail) = audio.as_chunks::<8>();
        assert!(tail.is_empty());

        frames
            .iter()
            .map(|bytes| {
                [
                    f32::from_le_bytes(bytes[..4].try_into().unwrap()),
                    f32::from_le_bytes(bytes[4..].try_into().unwrap()),
                ]
            })
            .collect()
    }

    fn collect(&mut self, options: wire::Start) -> Vec<Stereo> {
        assert!(!options.looping);
        let offset = options.offset;
        let started = self.start(options);
        let mut audio = Vec::new();

        loop {
            let block = self.pull(started.session);

            if block.is_empty() {
                break;
            }

            audio.extend(block);
            assert!(audio.len() as u64 + offset <= started.frames);
        }

        assert_eq!(audio.len() as u64 + offset, started.frames);

        audio
    }

    fn cutoff(&mut self, session: u64, value: f64, frame: Option<u64>) -> Reply {
        self.request(Command::Automate(wire::Automate {
            session,
            stage: 1,
            control: 0,
            value,
            frame,
        }))
    }
}

#[track_caller]
fn compare(a: &[Stereo], b: &[Stereo]) {
    assert_eq!(a.len(), b.len());
    assert_eq!(
        a.iter().zip(b).position(|(x, y)| x != y),
        None,
        "first mismatched sample"
    );
}

#[test]
#[ignore = "Requires a built CLI, local Archie files and licensed VST3s"]
fn studio_playback() {
    let root = std::path::PathBuf::from(
        env::var_os("MUSIC_ROOT").expect("Set MUSIC_ROOT to the workspace root"),
    );
    let expected = offline(&root, 0, 0);
    let bass = offline(&root, 3, 2);
    let takes = tempfile::tempdir().unwrap();
    let (mut host, mut client) = Client::connect(&root, takes.path(), &[]);

    let Reply::Catalog(catalog) = client.request(Command::Catalog(wire::Empty {})) else {
        panic!("Missing player catalog");
    };

    assert_eq!(catalog.rate, 48000);
    assert_eq!(catalog.performances[0].notes.len(), 247);
    assert_eq!(catalog.performances[0].start_beat, 262.0);

    let cues = &catalog.chains[0].stages[2].cues;
    assert_eq!(
        cues.iter().map(|c| c.frame).collect::<Vec<_>>(),
        [67621, 84138, 332483, 348914]
    );
    assert_eq!(catalog.chains[0].stages[1].controls[0].name, "Frequency");

    let options = |performance, chain: u32| {
        let stages = &catalog.chains[chain as usize].stages;

        wire::Start {
            performance,
            chain,
            bypass: vec![false; stages.len()],
            values: stages
                .iter()
                .map(|s| wire::Values {
                    values: s.controls.iter().map(|c| c.value).collect(),
                })
                .collect(),
            ..Default::default()
        }
    };

    let ghost = options(0, 0);
    let start = Instant::now();
    let live = client.collect(ghost.clone());
    compare(&live, &expected);

    eprintln!(
        "Ghost stream including startup {:.1}x realtime",
        live.len() as f64 / 48000. / start.elapsed().as_secs_f64()
    );

    let seek = 178965;
    compare(
        &client.collect(wire::Start {
            offset: seek,
            ..ghost.clone()
        }),
        &live[seek as usize..],
    );
    compare(&client.collect(options(3, 2)), &bass);

    let stem = read_wav(&root.join("local/archie/poly/Others-48k.wav"))
        .unwrap()
        .1;
    compare(
        &client.collect(wire::Start {
            reference: true,
            ..ghost.clone()
        }),
        &stem,
    );

    let flat = client.collect(options(0, 1));
    let bypass = client.collect(wire::Start {
        bypass: vec![false, false, true],
        ..ghost.clone()
    });
    compare(&flat, &bypass);

    check_shelf(&live, &flat);

    let phrase = client.collect(options(1, 1));
    let light = client.collect(options(2, 1));
    compare(&phrase[..48000], &light[..48000]);
    assert!(phrase != light && phrase != flat);

    check_cutoff(&mut client, ghost.clone(), &live, &root, takes.path());
    check_loop(&mut client, ghost, options(0, 1), &live);

    assert!(matches!(
        client.request(Command::Shutdown(wire::Empty {})),
        Reply::Shutdown(_)
    ));
    assert!(host.0.wait().unwrap().success());
}

fn check_cutoff(
    client: &mut Client,
    ghost: wire::Start,
    live: &[Stereo],
    root: &Path,
    takes: &Path,
) {
    let reference = client.start(wire::Start {
        reference: true,
        ..ghost.clone()
    });

    assert!(matches!(
        client.cutoff(reference.session, 0.1, None),
        Reply::Error(_)
    ));

    let dry = client.start(wire::Start {
        bypass: vec![false, true, false],
        ..ghost.clone()
    });
    assert!(matches!(
        client.cutoff(dry.session, 0.1, None),
        Reply::Error(_)
    ));

    let started = client.start(wire::Start {
        record: true,
        ..ghost.clone()
    });
    let session = started.session;
    assert!(matches!(
        client.cutoff(dry.session, 0.1, None),
        Reply::Error(_)
    ));
    assert!(matches!(
        client.cutoff(session, f64::NAN, None),
        Reply::Error(_)
    ));

    let mut edited = client.pull(session);
    assert!(matches!(
        client.cutoff(session, 0.1, Some(0)),
        Reply::Error(_)
    ));

    let frame = 24989;
    assert_eq!(
        client.cutoff(session, 0.15, Some(frame)),
        Reply::Applied(wire::Applied { frame, value: 0.15 })
    );

    while edited.len() < 36000 {
        let block = client.pull(session);
        assert!(!block.is_empty());
        edited.extend(block);
    }

    let first = edited.iter().zip(live).position(|(a, b)| a != b).unwrap();
    eprintln!("Micro scheduled at {frame}, first different sample {first}");
    assert!((frame..frame + 512).contains(&(first as u64)));

    let mut gesture = Vec::new();

    for step in 1..=32 {
        let value = step as f64 / 32.;
        let at = edited.len() as u64;
        gesture.push((at, value));

        assert_eq!(
            client.cutoff(session, value, None),
            Reply::Applied(wire::Applied { frame: at, value })
        );
        edited.extend(client.pull(session));
    }

    while edited.len() < live.len() {
        let block = client.pull(session);
        assert!(!block.is_empty());
        edited.extend(block);
    }

    assert_eq!(edited.len(), live.len());
    assert!(client.pull(session).is_empty());

    let Reply::Stopped(wire::Stopped {
        recording: Some(doc),
    }) = client.request(Command::Stop(wire::Session { session }))
    else {
        panic!("Missing take");
    };

    assert_eq!(doc.count(), 33);
    let lane = &doc.stages[1].controls[0];
    assert_eq!(lane.initial, 0.78);
    assert_eq!(lane.points[0].frame, frame);

    for (point, (at, value)) in lane.points[1..].iter().zip(gesture) {
        assert_eq!((point.frame, point.value), (at, value));
    }

    let Reply::Saved(saved) = client.request(Command::Save(doc.clone())) else {
        panic!("Could not save recorded gesture");
    };

    let path = takes.join(saved.name);
    let mut saved = crate::automation::Automation::read(&path).unwrap();
    assert_eq!(saved, doc);

    let replay = wire::Start {
        automation: Some(saved.clone()),
        ..ghost.clone()
    };
    compare(&edited, &client.collect(replay.clone()));

    let looped = client.start(wire::Start {
        offset: live.len() as u64 - 37,
        looping: true,
        ..replay.clone()
    });

    let second = (0..43)
        .flat_map(|_| client.pull(looped.session))
        .collect::<Vec<_>>();
    compare(&edited[live.len() - 37..], &second[..37]);

    // After its short smoothing window Micro should return to the initial
    // cutoff. Use another continuous session for the evolving instrument.
    let clean = client.start(wire::Start {
        offset: live.len() as u64 - 37,
        looping: true,
        ..ghost.clone()
    });

    let baseline = (0..43)
        .flat_map(|_| client.pull(clean.session))
        .collect::<Vec<_>>();
    let next = 37 + frame as usize;
    compare(&second[16000..next], &baseline[16000..next]);
    assert!(second[next..] != baseline[next..]);

    let seek = frame + 18000;
    compare(
        &edited[seek as usize..],
        &client.collect(wire::Start {
            offset: seek,
            ..replay
        }),
    );

    let out = takes.join("offline");
    render_take(root, &path, &out, &edited, 33);
    check_fit(root, takes, &path, &ghost, &edited);

    // Removing the instrument's second effect must retain the slot names,
    // and the same recording should still describe the first effect.
    let mut without_eq = saved.clone();
    without_eq.stages[2].bypass = true;
    let path = takes.join(without_eq.save_new(takes).unwrap());

    let audio = client.collect(wire::Start {
        automation: Some(without_eq),
        ..ghost.clone()
    });

    assert!(audio != edited);
    let out = takes.join("without-eq");
    render_take(root, &path, &out, &audio, 33);
    assert!(out.join("stage-1.vstpreset").exists());
    assert!(!out.join("stage-2.vstpreset").exists());

    // Moving just the first point must restore the baseline up to its new frame.
    saved.stages[1].controls[0].points[0].frame += 3000;

    let moved = client.collect(wire::Start {
        automation: Some(saved),
        ..ghost
    });

    let end = frame as usize + 3000;
    compare(&live[..end], &moved[..end]);
    assert!(moved[..end] != edited[..end]);
    assert!(moved[end..end + 3000] != live[end..end + 3000]);
    eprintln!("33 recorded points reproduced across stream, seek and CLI, including preset recall");
}

// Reuse the gesture actually returned by this session. An independent bridge
// reads the fitted JSON and must stream the same samples as the search export.
fn check_fit(root: &Path, temp: &Path, input: &Path, ghost: &wire::Start, original: &[Stereo]) {
    let config = temp.join("mini.json");
    let out = temp.join("fit");

    let settings = serde_json::json!({
        "stage":"Micro", "control":"Frequency",
        "envelope":{"min":0.0, "max":1.0, "search":{"budget":3, "rounds":1, "initial_step":0.25}},
        "weights":{"spectrum":1.0, "envelope":0.1, "bands":[]}
    });

    std::fs::write(&config, settings.to_string()).unwrap();

    let fit = cli(root)
        .args(["--json", "synth", "optimise-automation", MANIFEST])
        .args([input, &config, &out])
        .output()
        .unwrap();

    assert!(
        fit.status.success(),
        "{}",
        String::from_utf8_lossy(&fit.stderr)
    );

    let report: serde_json::Value = serde_json::from_slice(&fit.stdout).unwrap();
    let scores = report["candidates"].as_array().unwrap();
    let loss = |i: usize| scores[i]["score"]["loss"].as_f64().unwrap();

    assert_eq!(scores.len(), 4);
    assert!(loss(3) <= loss(1) && loss(1) <= loss(0));
    compare(
        &read_wav(&out.join("recorded/chain.wav")).unwrap().1,
        original,
    );

    let before = crate::automation::Automation::read(input).unwrap();
    let names = ["recorded", "shift", "constant", "independent"];

    let mut args = names
        .iter()
        .flat_map(|name| {
            [
                "--audition".to_owned(),
                format!("{name}={}/automation.json", out.join(name).display()),
            ]
        })
        .collect::<Vec<_>>();

    let mut alternate = before.clone();
    alternate.chain = "Serum Velocity + Micro".into();
    alternate.stages.pop();
    let alternate_path = alternate.save_new(temp).unwrap();

    args.extend([
        "--audition".to_owned(),
        format!("No shelf={}", temp.join(alternate_path).display()),
    ]);

    let mut phrase = alternate.clone();
    phrase.performance = "Others · Phrase".into();
    let phrase_path = phrase.save_new(temp).unwrap();

    args.extend([
        "--audition".to_owned(),
        format!("Other MIDI={}", temp.join(phrase_path).display()),
    ]);

    let (_host, mut client) = Client::connect(root, temp, &args);

    let Reply::Catalog(catalog) = client.request(Command::Catalog(wire::Empty {})) else {
        panic!("Missing comparison catalog");
    };

    assert_eq!(catalog.auditions.len(), names.len() + 2);
    let other = &catalog.auditions[names.len()];
    assert_eq!(other.automation, alternate);
    assert_eq!(other.reference_gain, catalog.auditions[0].reference_gain);

    let stream = client.collect(wire::Start {
        chain: 1,
        automation: Some(alternate),
        ..ghost.clone()
    });

    let adjusted_rms = |stream: &[Stereo], gain: f64| {
        let power = stream
            .as_flattened()
            .iter()
            .map(|s| f64::from(*s).powi(2))
            .sum::<f64>();

        (power / (2 * stream.len()) as f64).sqrt() * gain
    };

    let mut rms = vec![adjusted_rms(&stream, other.gain)];

    let second = &catalog.auditions[names.len() + 1];
    assert_eq!(second.automation, phrase);
    assert_eq!(second.reference_gain, other.reference_gain);

    let variant = client.collect(wire::Start {
        performance: 1,
        chain: 1,
        automation: Some(phrase),
        ..ghost.clone()
    });

    assert_ne!(variant, stream);
    rms.push(adjusted_rms(&variant, second.gain));

    for (audition, name) in catalog.auditions.into_iter().zip(names) {
        let doc = audition.automation;
        let lane = &doc.stages[1].controls[0];
        let mut unchanged = doc.clone();
        unchanged.stages[1].controls[0] = before.stages[1].controls[0].clone();

        assert_eq!(unchanged, before);
        assert_eq!(audition.name, name);
        assert!((0.0..=1.0).contains(&audition.gain));
        assert!(audition.reference_gain > 0.0 && audition.reference_gain <= 1.0);

        if name == "constant" {
            assert!(lane.points.is_empty());
        } else {
            let frames = lane.points.iter().map(|p| p.frame);
            assert!(frames.eq(before.stages[1].controls[0].points.iter().map(|p| p.frame)));
        }

        let rendered = read_wav(&out.join(name).join("chain.wav")).unwrap().1;

        let stream = client.collect(wire::Start {
            automation: Some(doc),
            ..ghost.clone()
        });

        compare(&stream, &rendered);

        rms.push(adjusted_rms(&stream, audition.gain));
    }

    assert!(rms[0] > 0.0 && rms.iter().all(|x| (x - rms[0]).abs() < 1e-8));
}

fn render_take(root: &Path, path: &Path, out: &Path, expected: &[Stereo], points: usize) {
    let render = cli(root)
        .args(["--json", "synth", "chain", MANIFEST])
        .arg(out)
        .arg("--automation")
        .arg(path)
        .output()
        .unwrap();

    assert!(
        render.status.success(),
        "{}",
        String::from_utf8_lossy(&render.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&render.stdout).unwrap();
    assert_eq!(report["automation_points"], points);
    assert_eq!(report["recall_peak_delta"], 0.0);
    compare(expected, &read_wav(&out.join("chain.wav")).unwrap().1);
}

fn check_loop(client: &mut Client, ghost: wire::Start, flat: wire::Start, live: &[Stereo]) {
    // The instrument can evolve between passes. Compare two continuous
    // streams with and without the shelf across their first wrap.
    const TAIL: usize = 37;

    let repeat = |options: wire::Start| wire::Start {
        looping: true,
        offset: (live.len() - TAIL) as u64,
        ..options
    };

    let without = client.start(repeat(flat));
    let baseline = (0..100)
        .flat_map(|_| client.pull(without.session))
        .collect::<Vec<_>>();

    let looped = client.start(repeat(ghost));
    let block = client.pull(looped.session);
    compare(&block[..TAIL], &live[live.len() - TAIL..]);
    assert_eq!(block.len(), 1024);

    let mut second = block.clone();

    for _ in 1..100 {
        second.extend(client.pull(looped.session));
    }

    check_shelf(&second[TAIL..], &baseline[TAIL..]);

    let Reply::Applied(edit) = client.cutoff(looped.session, 0.55, None) else {
        panic!("Loop lost its session");
    };

    assert!(edit.frame >= looped.frames + (second.len() - TAIL) as u64);
    assert!(matches!(
        client.request(Command::Stop(wire::Session {
            session: looped.session
        })),
        Reply::Stopped(_)
    ));
}

fn check_shelf(live: &[Stereo], flat: &[Stereo]) {
    // Each original high stab and the next hit change. Leave smoothing room.
    let mut last = 0;

    for (start, end) in [(3922, 4405), (4880, 5364), (19284, 19767), (20237, 20724)] {
        let frame = |tick| music_performance::frame_at_tick(tick, 960, 174.);
        let (a, b) = (frame(start), frame(end));

        if b > live.len() {
            break;
        }

        compare(&live[last..a], &flat[last..a]);
        assert!(live[a..b] != flat[a..b]);
        last = b + 1024;
    }

    compare(&live[last..], &flat[last..]);
}
