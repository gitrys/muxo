import { describe, expect, it } from "vitest";
import type { AlignResult_Serialize, Job_Serialize, SpeechLane, Track_Serialize } from "@/bindings";
import {
  alignResultOf,
  audioSyncKeyAction,
  channelsLabel,
  defaultsFor,
  folderOf,
  formatOffset,
  jobPhase,
  keyRepeats,
  IMAGE_SUBTITLE,
  keptIfEmpty,
  measureBlocker,
  newFileFolder,
  newTrackSummary,
  parseOffset,
  pickFilters,
  earsLabel,
  playBlocker,
  playFrom,
  preferredTrack,
  replaceBlocker,
  replaceQuestion,
  resultSummary,
  sameSound,
  soundStatus,
  speechFor,
  laneLabel,
  speechChanged,
  speechOptions,
  speechSources,
  speechSummary,
  speedOf,
  stretchable,
  stretchSummary,
  stretchOf,
  targetText,
  trackOptions,
  wishOf,
  withItem,
  writeBlocker,
  writeWarning,
} from "./audio-sync";

function track(id: number, extra: Partial<Track_Serialize> = {}): Track_Serialize {
  return {
    id,
    kind: "audio",
    codec: "AC-3",
    language: "ger",
    languageIetf: "de",
    name: null,
    channels: 6,
    flags: {
      default: false,
      forced: false,
      enabled: true,
      hearingImpaired: false,
      visualImpaired: false,
      commentary: false,
      original: false,
    },
    cues: null,
    cuesEstimated: false,
    frameDurationNs: null,
    audioProfile: null,
    number: id + 1,
    external: null,
    ...extra,
  };
}

function job(state: Job_Serialize["state"], extra: Partial<Job_Serialize> = {}): Job_Serialize {
  return {
    id: 7,
    kind: "audio-align",
    title: "Line up audio",
    subject: "/films/a.mkv",
    track: null,
    state,
    progress: null,
    message: null,
    error: null,
    outcome: null,
    attempts: 1,
    createdAt: null,
    updatedAt: null,
    ...extra,
  };
}

function result(extra: Partial<AlignResult_Serialize> = {}): AlignResult_Serialize {
  return {
    verdict: "constant",
    offsetMs: -1250,
    ratio: 1,
    frameRates: null,
    points: [
      { atMs: 1000, offsetMs: -1250, confidence: 3, used: true },
      { atMs: 2000, offsetMs: -1250, confidence: 3, used: true },
      { atMs: 3000, offsetMs: 400, confidence: 1.1, used: false },
    ],
    referenceMs: 45_000,
    otherMs: 46_250,
    speech: [],
    ...extra,
  };
}

const names = new Map([
  ["de", "German"],
  ["en", "English"],
]);

describe("pickFilters", () => {
  it("offers videos for the reference and videos or audio files for the track to add", () => {
    expect(pickFilters("reference").map((f) => f.name)).toEqual(["Videos"]);
    const [both, audio] = pickFilters("other");
    expect(both.extensions).toContain("mkv");
    expect(both.extensions).toContain("ac3");
    // mka is in both lists, once in the combined one.
    expect(both.extensions.filter((e) => e === "mka")).toHaveLength(1);
    expect(audio.extensions).toEqual(expect.arrayContaining(["dts", "flac", "eac3", "thd"]));
  });
});

describe("tracks", () => {
  it("labels audio tracks numbered among the audio tracks, with language, codec, channels and name", () => {
    const tracks = [
      track(0, { kind: "video", codec: "AVC" }),
      track(1, { languageIetf: "en", language: "eng", name: "English" }),
      track(2, { codec: "E-AC-3", channels: 2 }),
      track(3, { language: null, languageIetf: null, channels: null }),
    ];
    expect(trackOptions(tracks, names)).toEqual([
      { id: 1, label: "1 · English · AC-3 · 5.1 · “English”" },
      { id: 2, label: "2 · German · E-AC-3 · 2.0" },
      { id: 3, label: "3 · AC-3" },
    ]);
  });

  it("says unusual channel counts as they are", () => {
    expect(channelsLabel(1)).toBe("1.0");
    expect(channelsLabel(8)).toBe("7.1");
    expect(channelsLabel(3)).toBe("3 ch");
    expect(channelsLabel(null)).toBeNull();
  });

  it("starts with the default audio track, else the first, and none without audio", () => {
    const flagged = track(2);
    flagged.flags = { ...flagged.flags, default: true };
    expect(preferredTrack([track(0, { kind: "video" }), track(1), flagged])).toBe(2);
    expect(preferredTrack([track(0, { kind: "video" }), track(1), track(2)])).toBe(1);
    expect(preferredTrack([track(0, { kind: "video" })])).toBeNull();
  });

  it("prefills language (IETF first) and name from the chosen track", () => {
    expect(defaultsFor(track(1, { name: "Deutsch" }))).toEqual({ language: "de", name: "Deutsch" });
    expect(defaultsFor(track(1, { languageIetf: null }))).toEqual({ language: "ger", name: "" });
    expect(defaultsFor(undefined)).toEqual({ language: "", name: "" });
  });
});

describe("offset", () => {
  it("reads whole milliseconds with a sign, also the typographic minus", () => {
    expect(parseOffset("-1250")).toBe(-1250);
    expect(parseOffset(" +480 ")).toBe(480);
    expect(parseOffset("−834")).toBe(-834);
    expect(parseOffset("0")).toBe(0);
    expect(parseOffset("-0")).toBe(0);
  });

  it("refuses anything else", () => {
    for (const text of ["", "-", "1.5", "12ms", "1e3", "999999999", "36000001"]) expect(parseOffset(text)).toBeNull();
    expect(parseOffset("36000000")).toBe(36_000_000);
  });

  it("shows seconds with a sign", () => {
    expect(formatOffset(-1250)).toBe("−1.250 s");
    expect(formatOffset(480)).toBe("+0.480 s");
    expect(formatOffset(0)).toBe("0.000 s");
  });
});

describe("jobPhase", () => {
  it("waits until the job is listed or while it is queued", () => {
    expect(jobPhase(undefined, "Measuring")).toEqual({ phase: "running", text: "Waiting…", percent: null });
    expect(jobPhase(job("queued"), "Measuring").phase).toBe("running");
  });

  it("shows the job's message and percent while it runs", () => {
    expect(jobPhase(job("running", { message: "Decoding the reference…", progress: 0.404 }), "Measuring")).toEqual({
      phase: "running",
      text: "Decoding the reference…",
      percent: 40,
    });
    expect(jobPhase(job("running"), "Measuring").text).toBe("Measuring…");
  });

  it("says how it ended", () => {
    expect(jobPhase(job("succeeded", { message: "Saved as a.mkv." }), "Adding the track")).toEqual({
      phase: "succeeded",
      text: "Saved as a.mkv.",
    });
    expect(jobPhase(job("failed", { error: "no audio" }), "Measuring").text).toBe("Measuring failed: no audio");
    expect(jobPhase(job("cancelled"), "Measuring").text).toBe("Measuring was cancelled.");
    expect(jobPhase(job("interrupted"), "Measuring").text).toBe("Measuring stopped when Muxo closed.");
  });

  it("takes the measurement only from a succeeded alignment", () => {
    const outcome = { kind: "audioAligned" as const, result: result() };
    expect(alignResultOf(job("succeeded", { outcome }))?.offsetMs).toBe(-1250);
    expect(alignResultOf(job("succeeded", { outcome: { kind: "audioMerged", path: "/a.mkv" } }))).toBeNull();
    expect(alignResultOf(job("running"))).toBeNull();
    expect(alignResultOf(undefined)).toBeNull();
  });
});

describe("resultSummary", () => {
  it("takes a constant offset into the field", () => {
    expect(resultSummary(result())).toEqual({
      tone: "success",
      title: "Constant offset: −1.250 s",
      detail: "2 of 3 windows agree",
      adopt: true,
    });
    expect(writeWarning(result(), true)).toBeNull();
  });

  it("takes the offset of another speed while the track is stretched (D174)", () => {
    const tempo = result({ verdict: "tempo", offsetMs: 834, ratio: 1.0427, frameRates: [25, 23.976023976] });
    const pal = resultSummary(tempo, true);
    expect(pal).toMatchObject({ tone: "success", title: "Runs at another speed (25 → 23.976 fps): stretched, +0.834 s", adopt: true });
    expect(pal.detail).not.toContain("later version");
    expect(writeWarning(tempo, true)).toBeNull();
    // Stretched by default.
    expect(resultSummary(tempo).adopt).toBe(true);
  });

  it("warns about another speed moved alone, and does not take its offset", () => {
    const tempo = result({ verdict: "tempo", ratio: 1.0427, frameRates: [25, 23.976023976] });
    const pal = resultSummary(tempo, false);
    expect(pal.tone).toBe("warning");
    expect(pal.title).toBe("Runs at another speed (25 → 23.976 fps)");
    expect(pal.adopt).toBe(false);
    expect(resultSummary(result({ verdict: "tempo", ratio: 1.01, frameRates: null }), false).title).toBe(
      "Runs at another speed (×1.0100)",
    );
    expect(writeWarning(tempo, false)).not.toBeNull();
  });

  it("does not stretch by a factor out of range", () => {
    const far = result({ verdict: "tempo", ratio: 1.5, frameRates: null });
    expect(stretchable(far)).toBe(false);
    expect(resultSummary(far, true)).toMatchObject({ tone: "warning", adopt: false });
    expect(writeWarning(far, true)).not.toBeNull();
    expect(speedOf(far, true, "resample", "flac")).toBeNull();
  });

  it("calls an unsure measurement no offset to go by", () => {
    const unsure = resultSummary(result({ verdict: "unsure" }));
    expect(unsure).toMatchObject({ tone: "warning", title: "No reliable offset", adopt: false });
    expect(unsure.detail).toContain("differ in cut");
  });
});

describe("stretching (D174)", () => {
  const tempo = result({ verdict: "tempo", offsetMs: 834, ratio: 1.0427, frameRates: [25, 23.976023976] });

  it("asks for the measured factor with the pitch and format chosen", () => {
    expect(speedOf(tempo, true, "keepPitch", "opus")).toEqual({ ratio: 1.0427, pitch: "keepPitch", format: "opus" });
  });

  it("asks for none when not stretched or for a constant offset", () => {
    expect(speedOf(tempo, false, "resample", "flac")).toBeNull();
    expect(speedOf(result(), true, "resample", "flac")).toBeNull();
    expect(speedOf(null, true, "resample", "flac")).toBeNull();
  });

  it("names the stretch in the line above the waves", () => {
    const speed = { ratio: 1.0427, pitch: "resample" as const, format: "flac" as const };
    expect(stretchSummary(tempo, speed)).toBe("stretched 25 → 23.976 fps, Resample, FLAC");
    expect(
      newTrackSummary({ offsetMs: 834, language: "de", name: "", target: "newFile", folder: { kind: "outputFolder" }, stretch: stretchSummary(tempo, speed) }),
    ).toBe("+0.834 s · stretched 25 → 23.976 fps, Resample, FLAC · de · own name · new file in the output folder");
  });
});

describe("speech", () => {
  const subtitle = (id: number, extra: Partial<Track_Serialize>) =>
    track(id, { kind: "subtitles", codec: "SubRip/SRT", channels: null, ...extra });
  const tracks = [
    track(1),
    subtitle(2, { cues: 1412, name: "Deutsch" }),
    subtitle(3, { codec: "HDMV PGS", language: "nor", languageIetf: null, cues: 980, cuesEstimated: true }),
    subtitle(4, { language: "eng", languageIetf: "en", flags: { ...track(4).flags, forced: true } }),
  ];

  it("offers the subtitle tracks numbered among them, image subtitles blocked", () => {
    expect(speechOptions(tracks, names)).toEqual([
      { id: 2, label: "1 · German · SubRip/SRT · 1,412 lines · “Deutsch”", short: "German", blocked: null },
      { id: 3, label: "2 · nor · HDMV PGS · ~980 lines", short: "nor", blocked: IMAGE_SUBTITLE },
      { id: 4, label: "3 · English · SubRip/SRT · forced", short: "English · forced", blocked: null },
    ]);
  });

  it("keeps a choice only for the file it was made for, and sends usable tracks and files", () => {
    const options = speechOptions(tracks, names);
    const choice = { path: "/a.mkv", tracks: [2, 3, 9], files: ["/a.de.srt"] };
    expect(speechFor(choice, "/b.mkv")).toEqual({ path: "/b.mkv", tracks: [], files: [] });
    expect(speechFor(choice, null)).toBeNull();
    expect(speechSources(speechFor(choice, "/a.mkv"), options)).toEqual([
      { kind: "track", id: 2 },
      { kind: "file", path: "/a.de.srt" },
    ]);
    expect(speechSources(null, options)).toEqual([]);
  });

  it("adds an item once and takes it out again", () => {
    expect(withItem([2], 4, true)).toEqual([2, 4]);
    expect(withItem([2, 4], 2, true)).toEqual([4, 2]);
    expect(withItem([2, 4], 2, false)).toEqual([4]);
  });

  it("names a lane by its track's language, or its file", () => {
    const options = speechOptions(tracks, names);
    const lane = (source: SpeechLane["source"]): SpeechLane => ({ side: "reference", source, lines: [] });
    expect(laneLabel(lane({ kind: "track", id: 4 }), options)).toBe("English · forced");
    expect(laneLabel(lane({ kind: "track", id: 9 }), options)).toBe("Track 9");
    expect(laneLabel(lane({ kind: "file", path: "C:\\subs\\a.de.srt" }), options)).toBe("a.de.srt");
  });

  it("sums up the chosen sources while folded in: usable tracks in the file's order, then files", () => {
    const options = speechOptions(tracks, names);
    // Picked in another order, an image subtitle and a track the file lacks among them.
    expect(speechSummary(options, [4, 3, 2, 9], ["C:\\subs\\a.de.srt"])).toBe("German, English · forced, a.de.srt");
    expect(speechSummary(options, [3], [])).toBe("None");
    expect(speechSummary([], [], [])).toBe("None");
  });

  it("notices when the subtitles chosen are not those the measurement read", () => {
    const read = result({
      speech: [
        { side: "reference", source: { kind: "track", id: 2 }, lines: [[1000, 2000]] },
        { side: "other", source: { kind: "file", path: "/b.srt" }, lines: [] },
      ],
    });
    const same = { reference: [{ kind: "track", id: 2 }], other: [{ kind: "file", path: "/b.srt" }] } as const;
    expect(speechChanged(read, { reference: [...same.reference], other: [...same.other] })).toBe(false);
    expect(speechChanged(read, { reference: [], other: [...same.other] })).toBe(true);
    expect(speechChanged(result(), { reference: [], other: [] })).toBe(false);
  });
});

describe("target", () => {
  it("names the new file and its folder for each choice", () => {
    expect(targetText("newFile", { kind: "outputFolder" }, "D:\\Films\\Film (2020).mp4", "E:\\Remux")).toBe(
      "Writes Film (2020).mkv to E:\\Remux; if that name is taken, Film (2020) (2).mkv and so on.",
    );
    expect(targetText("newFile", { kind: "besideReference" }, "/films/Film.mkv", "/out")).toBe(
      "Writes Film.merged.mkv to /films; if that name is taken, Film.merged (2).mkv and so on.",
    );
    expect(targetText("newFile", { kind: "chosen", path: "/elsewhere" }, "/films/Film.mkv", null)).toBe(
      "Writes Film.mkv to /elsewhere; if that name is taken, Film (2).mkv and so on.",
    );
    expect(targetText("newFile", null, "/films/Film.mkv", null)).toBe("Choose the folder for the new file.");
    expect(targetText("replaceSource", { kind: "outputFolder" }, "/films/Film.mkv", null)).toBe(
      "Replaces Film.mkv; the original goes to the Recycle Bin.",
    );
    expect(replaceQuestion("C:\\Films\\Film.mkv")).toBe("Replace Film.mkv? The original goes to the Recycle Bin.");
  });

  it("takes the output folder only while one is set, and a chosen folder once there is one", () => {
    expect(newFileFolder("outputFolder", "/out", null)).toEqual({ kind: "outputFolder" });
    expect(newFileFolder("outputFolder", null, null)).toEqual({ kind: "besideReference" });
    expect(newFileFolder("besideReference", "/out", "/x")).toEqual({ kind: "besideReference" });
    expect(newFileFolder("chosen", "/out", "/x")).toEqual({ kind: "chosen", path: "/x" });
    expect(newFileFolder("chosen", "/out", null)).toBeNull();
  });

  it("finds the folder of Windows and Linux paths, keeping a root's separator", () => {
    expect(folderOf("C:\\Films\\a.mkv")).toBe("C:\\Films");
    expect(folderOf("C:\\a.mkv")).toBe("C:\\");
    expect(folderOf("/a.mkv")).toBe("/");
    expect(folderOf("/films/a.mkv")).toBe("/films");
  });

  it("replaces only an MKV file", () => {
    expect(replaceBlocker("/films/a.MKV")).toBeNull();
    expect(replaceBlocker("/films/a.mp4")).not.toBeNull();
    expect(replaceBlocker(null)).toBeNull();
  });
});

describe("blockers", () => {
  const ready = { reference: "/a.mkv", referenceTrack: 1, other: "/b.ac3", otherTrack: 0, measuring: false };

  it("lets measuring start only with both tracks chosen and nothing measuring", () => {
    expect(measureBlocker(ready)).toBeNull();
    expect(measureBlocker({ ...ready, reference: null })).toBe("Choose the reference file first");
    expect(measureBlocker({ ...ready, referenceTrack: null })).toBe("Choose an audio track of the reference");
    expect(measureBlocker({ ...ready, otherTrack: null })).toBe("Choose the audio track to sync against");
    expect(measureBlocker({ ...ready, measuring: true })).toBe("The offset is being measured");
  });

  it("lets writing start without a measurement, but with a valid offset", () => {
    const write = {
      reference: "/a.mkv",
      other: "/b.ac3",
      otherTrack: 0,
      offset: 0,
      target: "newFile" as const,
      folder: { kind: "outputFolder" as const },
      writing: false,
    };
    expect(writeBlocker(write)).toBeNull();
    expect(writeBlocker({ ...write, offset: null })).toMatch(/milliseconds/);
    expect(writeBlocker({ ...write, other: null })).toBe("Choose the other release first");
    expect(writeBlocker({ ...write, writing: true })).toBe("The track is being added");
    expect(writeBlocker({ ...write, folder: null })).toBe("Choose the folder for the new file");
    expect(writeBlocker({ ...write, folder: null, target: "replaceSource" })).toBeNull();
  });

  it("sends an empty language or name as the track's own", () => {
    expect(keptIfEmpty("  ")).toBeNull();
    expect(keptIfEmpty(" de ")).toBe("de");
  });
});

describe("playing", () => {
  const mark = { fromMs: 30_000, toMs: 31_200 };

  it("plays only after a measurement, with a valid offset and its sound ready", () => {
    const ready = { state: "ready" } as const;
    expect(playBlocker({ measured: true, offset: 6011, sound: ready })).toBeNull();
    expect(playBlocker({ measured: false, offset: 6011, sound: ready })).toMatch(/^Measure the offset first/);
    expect(playBlocker({ measured: true, offset: null, sound: ready })).toMatch(/milliseconds/);
    expect(playBlocker({ measured: true, offset: 6011, sound: { state: "asking" } })).toMatch(/^Looking for the sound/);
    expect(playBlocker({ measured: true, offset: 6011, sound: { state: "preparing", percent: 40 } })).toBe(
      "Preparing the sound of both tracks… 40 %",
    );
    expect(playBlocker({ measured: true, offset: 6011, sound: { state: "preparing", percent: null } })).toBe(
      "Preparing the sound of both tracks…",
    );
    const none = { state: "noOutput", message: "No sound output was found." } as const;
    expect(playBlocker({ measured: true, offset: 6011, sound: none })).toBe("No sound output was found.");
  });

  it("knows the sound from the backend's answer and the job preparing it (D155)", () => {
    expect(soundStatus(null, undefined)).toEqual({ state: "asking" });
    expect(soundStatus({ state: "ready" }, undefined)).toEqual({ state: "ready" });
    const preparing = { state: "preparing", job: 7 } as const;
    expect(soundStatus(preparing, undefined)).toEqual({ state: "preparing", percent: null });
    expect(soundStatus(preparing, { state: "queued", progress: null, message: null })).toEqual({
      state: "preparing",
      percent: null,
    });
    expect(soundStatus(preparing, { state: "running", progress: 0.404, message: "Preparing…" })).toEqual({
      state: "preparing",
      percent: 40,
    });
    // Succeeded: still preparing until the tab has asked again.
    expect(soundStatus(preparing, { state: "succeeded", progress: 1, message: "Sound ready" })).toEqual({
      state: "preparing",
      percent: null,
    });
    expect(soundStatus(preparing, { state: "failed", progress: null, message: "ffmpeg failed" })).toEqual({
      state: "failed",
      message: "ffmpeg failed",
    });
    expect(soundStatus(preparing, { state: "cancelled", progress: null, message: null })).toMatchObject({
      state: "failed",
    });
    expect(soundStatus({ state: "noOutput", message: "No sound" }, undefined)).toEqual({
      state: "noOutput",
      message: "No sound",
    });
  });

  it("shows the ears as the reference's share on the left, then the right", () => {
    expect(earsLabel(50)).toBe("50/50");
    expect(earsLabel(70)).toBe("70/30");
    expect(earsLabel(100)).toBe("100/0");
  });

  it("starts at the line, or at the start of the mark when the line is outside it", () => {
    expect(playFrom(null, null)).toBe(0);
    expect(playFrom(12_000, null)).toBe(12_000);
    expect(playFrom(30_500, mark)).toBe(30_500);
    expect(playFrom(30_000, mark)).toBe(30_000);
    // Stopped at the end of the stretch: played once more from its start.
    expect(playFrom(31_200, mark)).toBe(30_000);
    expect(playFrom(29_999, mark)).toBe(30_000);
    expect(playFrom(null, mark)).toBe(30_000);
  });

  it("plays the mark once or looped, and nothing without one", () => {
    expect(stretchOf(null, true)).toBeNull();
    expect(stretchOf({ fromMs: 5000, toMs: 5000 }, true)).toBeNull();
    expect(stretchOf(mark, true)).toEqual({ fromMs: 30_000, toMs: 31_200, looped: true });
    expect(stretchOf(mark, false)).toEqual({ fromMs: 30_000, toMs: 31_200, looped: false });
  });

  it("asks for the measured tracks with the sound of the tab, and sees what is already asked", () => {
    const lanes = { reference: { path: "/ref.mkv", track: 1 }, other: { path: "/dub.ac3", track: 0 } };
    const sound = { offsetMs: 6011, hear: "both" as const, ears: 70, stretch: stretchOf(mark, true), ratio: null };
    const wish = wishOf(lanes, sound, true, 30_000);
    expect(wish).toEqual({
      referencePath: "/ref.mkv",
      referenceTrackId: 1,
      addPath: "/dub.ac3",
      addTrackId: 0,
      offsetMs: 6011,
      hear: "both",
      ears: 70,
      stretch: { fromMs: 30_000, toMs: 31_200, looped: true },
      ratio: null,
      playing: true,
      atMs: 30_000,
    });
    expect(sameSound(wish, sound)).toBe(true);
    expect(sameSound(wish, { ...sound, offsetMs: 6012 })).toBe(false);
    expect(sameSound(wish, { ...sound, hear: "trackToAdd" })).toBe(false);
    expect(sameSound(wish, { ...sound, ears: 100 })).toBe(false);
    expect(sameSound(wish, { ...sound, stretch: stretchOf(mark, false) })).toBe(false);
    expect(sameSound(wish, { ...sound, stretch: null })).toBe(false);
    expect(sameSound(wishOf(lanes, { ...sound, stretch: null }, false, null), { ...sound, stretch: null })).toBe(true);
  });

  it("asks for the track stretched while it is written stretched (D174)", () => {
    const lanes = { reference: { path: "/ref.mkv", track: 1 }, other: { path: "/dub.ac3", track: 0 } };
    const sound = { offsetMs: 834, hear: "both" as const, ears: 50, stretch: null, ratio: 1.0427 };
    const wish = wishOf(lanes, sound, true, null);
    expect(wish.ratio).toBe(1.0427);
    expect(sameSound(wish, sound)).toBe(true);
    expect(sameSound(wish, { ...sound, ratio: null })).toBe(false);
  });

});

describe("keys (D147)", () => {
  const press = (key: string, more: { shiftKey?: boolean; defaultPrevented?: boolean } = {}) => ({
    key,
    altKey: false,
    ctrlKey: false,
    metaKey: false,
    shiftKey: more.shiftKey ?? false,
    defaultPrevented: more.defaultPrevented ?? false,
  });
  const body = { tagName: "BODY" };

  it("acts on the page and on the waves", () => {
    expect(audioSyncKeyAction(press("."), body, false)).toBe("plus10");
    expect(audioSyncKeyAction(press(" "), null, false)).toBe("play");
    expect(audioSyncKeyAction(press("ArrowRight"), { tagName: "CANVAS" }, false)).toBe("ahead");
  });

  it("leaves text fields, dialogs, menus and keys taken already alone", () => {
    expect(audioSyncKeyAction(press("."), { tagName: "INPUT", type: "text" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("1"), { tagName: "TEXTAREA" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("2"), body, true)).toBeNull();
    expect(audioSyncKeyAction(press("3", { defaultPrevented: true }), body, false)).toBeNull();
  });

  it("leaves Space and the arrows to a focused control, but not the other keys", () => {
    expect(audioSyncKeyAction(press(" "), { tagName: "BUTTON" }, false)).toBeNull();
    expect(audioSyncKeyAction(press(" "), { tagName: "INPUT", type: "checkbox" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("ArrowLeft"), { tagName: "INPUT", type: "range" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("ArrowRight"), { tagName: "DIV", role: "radio" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("ArrowRight"), { tagName: "DIV", role: "tab" }, false)).toBeNull();
    // A focused resize line (ta04 A10) takes all four arrows, also the ones it does not use.
    expect(audioSyncKeyAction(press("ArrowUp"), { tagName: "DIV", role: "separator" }, false)).toBeNull();
    expect(audioSyncKeyAction(press("."), { tagName: "BUTTON" }, false)).toBe("plus10");
    expect(audioSyncKeyAction(press("2"), { tagName: "DIV", role: "radio" }, false)).toBe("hearTrackToAdd");
  });

  it("repeats moving the line and the offset only", () => {
    expect(keyRepeats("plus1")).toBe(true);
    expect(keyRepeats("farBack")).toBe(true);
    expect(keyRepeats("play")).toBe(false);
    expect(keyRepeats("hearBoth")).toBe(false);
    expect(keyRepeats("loop")).toBe(false);
  });
});

describe("new track summary (D149)", () => {
  const state = { offsetMs: 6011, language: "de", name: "Deutsch DD 5.1", target: "newFile" as const };

  it("names offset, language, name and where in one line", () => {
    expect(newTrackSummary({ ...state, folder: { kind: "outputFolder" } })).toBe(
      "+6.011 s · de · Deutsch DD 5.1 · new file in the output folder",
    );
    expect(newTrackSummary({ ...state, folder: { kind: "besideReference" } })).toMatch(/new file beside the reference$/);
    expect(newTrackSummary({ ...state, folder: { kind: "chosen", path: "D:/Series/Show" } })).toMatch(
      /new file in Show$/,
    );
    expect(newTrackSummary({ ...state, folder: null })).toMatch(/new file, folder to choose$/);
    expect(newTrackSummary({ ...state, target: "replaceSource", folder: null })).toMatch(/replaces the reference$/);
  });

  it("says when the track keeps its own language or name, and when the offset is not valid", () => {
    expect(newTrackSummary({ ...state, offsetMs: null, language: " ", name: "", folder: { kind: "outputFolder" } })).toBe(
      "no valid offset · own language · own name · new file in the output folder",
    );
  });
});
