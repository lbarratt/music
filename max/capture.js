// Max js runs this on the low-priority thread. Only MSP touches the signal.
autowatch = 0;
inlets = 1;
outlets = 2;

var root = String(jsarguments[1]);
var folder = root + "/local/capture/";
var active = null;
var last = "";
var timer = new Task(poll, this);

function show(text) {
    outlet(1, "set", text);
}

function write(name, result) {
    var file = new File(folder + name, "write", "TEXT");

    if (!file.isopen) {
        throw new Error("Cannot open " + name);
    }

    file.eof = 0;
    file.writestring(JSON.stringify(result) + "\n");
    file.close();
}

function readRequest() {
    var file = new File(folder + "request.txt", "read");

    if (!file.isopen) {
        return "";
    }

    var line = file.readline(80);

    file.close();

    return String(line).replace(/\s+$/, "");
}

function bang() {
    timer.cancel();
    timer.interval = 200;
    timer.repeat();

    show("Ready");
    write("ready.json", { loaded: Date.now(), root: root });
}

function get(api, property) {
    return api.get(property).join(" ");
}

function inspect(song) {
    var track = new LiveAPI(null, "this_device canonical_parent");
    var clip = new LiveAPI(null, track.unquotedpath + " arrangement_clips 0");
    var instrument = new LiveAPI(null, track.unquotedpath + " devices 0");
    var tracks = [];

    for (var i = 0; i < song.getcount("tracks"); ++i) {
        var item = new LiveAPI(null, "live_set tracks " + i);

        tracks.push({
            name: get(item, "name"),
            muted: Number(get(item, "mute")),
            solo: Number(get(item, "solo")),
            grouped: Number(get(item, "is_grouped"))
        });
    }

    return {
        path: get(song, "file_path"),
        bpm: Number(get(song, "tempo")),
        playing: Number(get(song, "is_playing")),
        recording: Number(get(song, "record_mode")),
        metronome: Number(get(song, "metronome")),
        sessionRecord: Number(get(song, "session_record")),
        loop: Number(get(song, "loop")),
        position: Number(get(song, "current_song_time")),
        insert: Number(get(song, "start_time")),
        track: get(track, "name"),
        devices: track.getcount("devices"),
        instrument: get(instrument, "class_name"),
        start: Number(get(clip, "start_time")),
        end: Number(get(clip, "end_time")),
        mutedClip: Number(get(clip, "muted")),
        tracks: tracks
    };
}

function requireSafe(state) {
    if (state.path !== root + "/local/Archie Lab Project/Archie Capture.als"
        || state.track !== "Archie Bass Candidate" || state.instrument !== "Operator"
        || state.devices !== 2 || state.start !== 262 || state.end !== 295
        || state.mutedClip !== 0 || state.bpm !== 174) {
        throw new Error("Expected the isolated Operator capture Set and 33-beat clip");
    }

    if (state.playing !== 0 || state.recording !== 0 || state.loop !== 0
        || state.sessionRecord !== 0 || state.metronome !== 0
        || !isFinite(state.position) || !isFinite(state.insert)) {
        throw new Error("Stop transport and disable recording, looping and metronome first");
    }

    for (var i = 0; i < state.tracks.length; ++i) {
        var track = state.tracks[i];

        if (track.solo !== 0 || (track.grouped !== 1 && track.muted !== 1)) {
            throw new Error("Mute all top-level tracks and clear solos in the capture copy");
        }
    }
}

function finish(reason) {
    var run = active;

    active = null;
    timer.interval = 200;
    outlet(0, 0);

    try {
        if (run.started) {
            run.song.call("stop_playing");
        }

        if (run.started || Number(get(run.song, "is_playing")) === 0) {
            run.song.set("start_time", run.insert);
            run.song.set("current_song_time", run.position);
        }
    } catch (error) {
        reason = String(error);
    }

    show(reason || "Ready");

    write(run.id + ".json", { id: run.id, error: reason, endBeat: run.beat });
}

function advance() {
    var run = active;
    var elapsed = Date.now() - run.time;

    if (elapsed > 17000) {
        finish("Playback watchdog expired");

        return;
    }

    if (!run.started) {
        if (elapsed < 180) {
            return;
        }

        var state = inspect(run.song);

        requireSafe(state);

        if (Math.abs(state.insert - 262) > 0.0001) {
            finish("Transport did not reach 66.3.1");

            return;
        }

        run.started = true;
        run.song.call("start_playing");

        show("Recording  /  33 beats");

        return;
    }

    run.beat = Number(get(run.song, "current_song_time"));

    if (elapsed > 1000 && (run.beat < 262 || Number(get(run.song, "is_playing")) !== 1)) {
        finish("Playback interrupted");
    } else if (run.beat >= 296) {
        finish(run.beat > 298 ? "Unexpected transport jump" : null);
    }
}

function poll() {
    try {
        if (active) {
            advance();

            return;
        }

        var line = readRequest();
        var match = /^(status|capture) (\d{13})$/.exec(line);

        if (!match || line === last || Math.abs(Date.now() - Number(match[2])) > 4000) {
            return;
        }

        last = line;

        var id = match[2];
        var reply = new File(folder + id + ".json", "read");

        if (reply.isopen) {
            reply.close();

            return;
        }

        var song = new LiveAPI(null, "live_set");
        var state = inspect(song);

        if (match[1] === "status") {
            write(id + ".json", { id: id, state: state });

            return;
        }

        requireSafe(state);

        var path = folder + id + ".wav";
        var existing = new File(path, "read");

        if (existing.isopen) {
            existing.close();

            throw new Error("Capture already exists");
        }

        active = {
            id: id,
            song: song,
            time: Date.now(),
            position: state.position,
            insert: state.insert,
            started: false
        };

        song.set("start_time", 262);

        outlet(0, "samptype", "float32");
        outlet(0, "open", path, "wave");
        outlet(0, 1);

        timer.interval = 40;
        show("Armed");
    } catch (error) {
        if (active) {
            finish(String(error));
        } else if (id) {
            show("Check capture settings");
            write(id + ".json", { id: id, error: String(error) });
        }
    }
}
