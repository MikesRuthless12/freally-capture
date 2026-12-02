/**
 * The remote-guest session (ui/src/remote/spike.ts) against a fake PeerJS,
 * fake media devices and a mocked studio: Gemini's review, B-41
 * (2026-12-01). Each test is one of the races or leaks it found.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

const h = vi.hoisted(() => {
  type Handler = (...args: unknown[]) => void;
  class Emitter {
    handlers = new Map<string, Handler[]>();
    on(event: string, callback: Handler) {
      const list = this.handlers.get(event) ?? [];
      list.push(callback);
      this.handlers.set(event, list);
      return this;
    }
    emit(event: string, ...args: unknown[]) {
      for (const callback of this.handlers.get(event) ?? []) callback(...args);
    }
  }
  class FakeConn extends Emitter {
    open = true;
    closed = false;
    peerConnection = null;
    constructor(
      public peer: string,
      public metadata: unknown = null,
    ) {
      super();
    }
    send = vi.fn();
    answer = vi.fn();
    close = vi.fn(() => {
      if (this.closed) return;
      this.closed = true;
      this.emit("close");
    });
  }
  const peers: FakePeer[] = [];
  class FakePeer extends Emitter {
    destroyed = false;
    calls: FakeConn[] = [];
    conns: FakeConn[] = [];
    constructor() {
      super();
      peers.push(this);
    }
    connect = vi.fn((peer: string) => {
      const conn = new FakeConn(peer);
      this.conns.push(conn);
      return conn;
    });
    call = vi.fn((peer: string, _stream: unknown, opts?: { metadata?: unknown }) => {
      const call = new FakeConn(peer, opts?.metadata ?? null);
      this.calls.push(call);
      return call;
    });
    destroy = vi.fn(() => {
      this.destroyed = true;
    });
    reconnect = vi.fn();
  }
  return {
    FakeConn,
    FakePeer,
    peers,
    addItem: vi.fn(),
    removeItem: vi.fn(() => Promise.resolve()),
    invoke: vi.fn(() => Promise.resolve()),
  };
});

vi.mock("peerjs", () => ({ default: h.FakePeer }));
vi.mock("@tauri-apps/api/core", () => ({ invoke: h.invoke }));
vi.mock("../api/commands", () => ({
  settingsGet: () => Promise.reject(new Error("browser mode")),
  studioAddItem: h.addItem,
  studioAutoGrid: vi.fn(() => Promise.resolve()),
  studioRemoveItem: h.removeItem,
  studioSetCenterView: vi.fn(() => Promise.resolve()),
}));

import type { SceneId } from "../api/types";
import {
  spikeGetState,
  spikeHost,
  spikeJoin,
  spikeSeatGuest,
  spikeSetGreenRoomDefault,
  spikeShareScreen,
  spikeStop,
  spikeToggleSelfMute,
} from "../remote/spike";

type FakeTrack = { kind: string; enabled: boolean; stop: ReturnType<typeof vi.fn> };
type FakeStream = MediaStream & { tracks: FakeTrack[] };

function fakeStream(kinds: string[] = ["video", "audio"]): FakeStream {
  const tracks: FakeTrack[] = kinds.map((kind) => ({
    kind,
    enabled: true,
    stop: vi.fn(),
    addEventListener: vi.fn(),
  }));
  return {
    tracks,
    getTracks: () => tracks,
    getAudioTracks: () => tracks.filter((track) => track.kind === "audio"),
    getVideoTracks: () => tracks.filter((track) => track.kind === "video"),
  } as unknown as FakeStream;
}

function deferred<T>() {
  let resolve!: (value: T) => void;
  const promise = new Promise<T>((done) => {
    resolve = done;
  });
  return { promise, resolve };
}

const flush = async () => {
  for (let i = 0; i < 10; i += 1) await Promise.resolve();
};

const SCENE = "scene-1" as unknown as SceneId;
let itemCount = 0;
let processorArgs: unknown[][] = [];
let audioClosed: Array<ReturnType<typeof vi.fn>> = [];
const media = {
  getUserMedia: vi.fn(() => Promise.resolve(fakeStream())),
  getDisplayMedia: vi.fn(() => Promise.resolve(fakeStream(["video"]))),
};

beforeEach(() => {
  h.peers.length = 0;
  itemCount = 0;
  processorArgs = [];
  audioClosed = [];
  h.addItem.mockReset();
  h.addItem.mockImplementation(() => {
    itemCount += 1;
    return Promise.resolve({ itemId: `item-${itemCount}`, sourceId: `src-${itemCount}` });
  });
  h.removeItem.mockClear();
  media.getUserMedia.mockReset();
  media.getUserMedia.mockImplementation(() => Promise.resolve(fakeStream()));
  media.getDisplayMedia.mockReset();
  media.getDisplayMedia.mockImplementation(() => Promise.resolve(fakeStream(["video"])));
  Object.defineProperty(navigator, "mediaDevices", { value: media, configurable: true });
  vi.spyOn(HTMLMediaElement.prototype, "play").mockResolvedValue(undefined);
  vi.spyOn(HTMLCanvasElement.prototype, "getContext").mockReturnValue({
    drawImage: vi.fn(),
    getImageData: () => ({ data: new Uint8ClampedArray(16) }),
  } as unknown as CanvasRenderingContext2D);
  (
    HTMLVideoElement.prototype as unknown as { requestVideoFrameCallback?: unknown }
  ).requestVideoFrameCallback = vi.fn(() => 1);
  class FakeAudioContext {
    destination = {};
    resume = vi.fn(() => Promise.resolve());
    close = vi.fn(() => Promise.resolve());
    constructor() {
      audioClosed.push(this.close);
    }
    createMediaStreamSource = vi.fn(() => ({ connect: vi.fn(), disconnect: vi.fn() }));
    createScriptProcessor = vi.fn((...args: unknown[]) => {
      processorArgs.push(args);
      return { connect: vi.fn(), disconnect: vi.fn(), onaudioprocess: null };
    });
  }
  (window as unknown as { AudioContext: unknown }).AudioContext = FakeAudioContext;
  spikeSetGreenRoomDefault(false);
});

afterEach(() => {
  spikeStop();
  vi.restoreAllMocks();
  vi.useRealTimers();
});

/** A host with one connected guest (control channel open). */
async function hostWithGuest(peerId = "guest-1") {
  await spikeHost(SCENE, 30);
  const peer = h.peers.at(-1)!;
  peer.emit("open", "host-id");
  const conn = new h.FakeConn(peerId);
  peer.emit("connection", conn);
  return { peer, conn };
}

describe("remote guests (Gemini's review, B-41)", () => {
  it("holds a guest's screen share in the green room until the guest is seated", async () => {
    spikeSetGreenRoomDefault(true);
    const { peer } = await hostWithGuest();
    const cam = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", cam);
    cam.emit("stream", fakeStream());
    const screen = new h.FakeConn("guest-1", { kind: "screen" });
    peer.emit("call", screen);
    screen.emit("stream", fakeStream(["video"]));
    await flush();
    expect(h.addItem).not.toHaveBeenCalled();

    spikeSeatGuest("guest-1");
    await flush();
    expect(h.addItem).toHaveBeenCalledTimes(2);
  });

  it("leaves no scene item and no frame pump behind when a guest drops mid-bridge", async () => {
    const pending = deferred<{ itemId: string; sourceId: string }>();
    h.addItem.mockImplementation(() => pending.promise);
    const { peer, conn } = await hostWithGuest();
    const cam = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", cam);
    cam.emit("stream", fakeStream());
    await flush();
    conn.close(); // the guest drops while its item is still being added
    await flush();
    pending.resolve({ itemId: "late-item", sourceId: "late-src" });
    await flush();
    expect(h.removeItem).toHaveBeenCalledWith(SCENE, "late-item");
    const rvfc = (HTMLVideoElement.prototype as unknown as { requestVideoFrameCallback: unknown })
      .requestVideoFrameCallback;
    expect(rvfc).not.toHaveBeenCalled();
  });

  it("stops a camera that arrives after the guest already left", async () => {
    const pending = deferred<FakeStream>();
    media.getUserMedia.mockImplementation(() => pending.promise);
    const joining = spikeJoin("host-id");
    spikeStop();
    const stream = fakeStream();
    pending.resolve(stream);
    await joining;
    await flush();
    expect(stream.tracks.every((track) => track.stop.mock.calls.length > 0)).toBe(true);
    expect(h.peers).toHaveLength(0);
  });

  it("stops a screen capture that arrives after the session ended", async () => {
    await hostWithGuest();
    const pending = deferred<FakeStream>();
    media.getDisplayMedia.mockImplementation(() => pending.promise);
    const sharing = spikeShareScreen(true);
    const peer = h.peers.at(-1)!;
    spikeStop();
    const stream = fakeStream(["video"]);
    pending.resolve(stream);
    await sharing;
    expect(stream.tracks[0].stop).toHaveBeenCalled();
    expect(peer.call).not.toHaveBeenCalled();
  });

  it("stops a talkback mic that arrives after the session ended", async () => {
    const pending = deferred<FakeStream>();
    const { peer } = await hostWithGuest();
    media.getUserMedia.mockImplementation(() => pending.promise);
    peer.emit("call", new h.FakeConn("guest-1", { kind: "cam" }));
    spikeStop();
    const mic = fakeStream(["audio"]);
    pending.resolve(mic);
    await flush();
    expect(mic.tracks[0].stop).toHaveBeenCalled();
  });

  it("closes a rejoining guest's earlier calls", async () => {
    const { peer } = await hostWithGuest();
    const first = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", first);
    const firstScreen = new h.FakeConn("guest-1", { kind: "screen" });
    peer.emit("call", firstScreen);
    peer.emit("call", new h.FakeConn("guest-1", { kind: "cam" }));
    peer.emit("call", new h.FakeConn("guest-1", { kind: "screen" }));
    expect(first.close).toHaveBeenCalled();
    expect(firstScreen.close).toHaveBeenCalled();
    expect(spikeGetState().guests).toHaveLength(1);
  });

  it("stops a rejoining guest's earlier camera bridge", async () => {
    const { peer } = await hostWithGuest();
    const first = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", first);
    first.emit("stream", fakeStream());
    await flush();
    expect(audioClosed).toHaveLength(1);
    const second = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", second);
    second.emit("stream", fakeStream());
    await flush();
    expect(audioClosed[0]).toHaveBeenCalled();
    expect(audioClosed[1]).not.toHaveBeenCalled();
  });

  it("pumps frames by animation frame where requestVideoFrameCallback is missing", async () => {
    delete (HTMLVideoElement.prototype as unknown as { requestVideoFrameCallback?: unknown })
      .requestVideoFrameCallback;
    const raf = vi.fn(() => 1);
    vi.stubGlobal("requestAnimationFrame", raf);
    const { peer } = await hostWithGuest();
    const cam = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", cam);
    cam.emit("stream", fakeStream());
    await flush();
    expect(spikeGetState().status).not.toMatch(/bridge failed/);
    expect(raf).toHaveBeenCalled();
    vi.unstubAllGlobals();
  });

  it("taps a guest's audio in stereo", async () => {
    const { peer } = await hostWithGuest();
    const cam = new h.FakeConn("guest-1", { kind: "cam" });
    peer.emit("call", cam);
    cam.emit("stream", fakeStream());
    await flush();
    expect(processorArgs).toEqual([[4096, 2, 2]]);
  });

  it("keeps a guest's own mute across an automatic rejoin", async () => {
    vi.useFakeTimers({ toFake: ["setTimeout", "clearTimeout"] });
    await spikeJoin("host-id");
    const first = h.peers.at(-1)!;
    first.emit("open", "guest-id");
    const conn = first.conns[0];
    conn.emit("open");
    spikeToggleSelfMute();
    expect(spikeGetState().gates?.selfGate).toBe(true);

    conn.emit("close"); // dropped, not ended: the guest redials
    await vi.advanceTimersByTimeAsync(2000);
    await flush();
    const second = h.peers.at(-1)!;
    expect(second).not.toBe(first);
    const stream = (media.getUserMedia.mock.results.at(-1)?.value ?? null) as Promise<FakeStream>;
    const mic = (await stream).getAudioTracks()[0];
    expect(mic.enabled).toBe(false);
    second.emit("open", "guest-id");
    const again = second.conns[0];
    again.emit("open");
    expect(spikeGetState().gates?.selfGate).toBe(true);
    expect(again.send).toHaveBeenCalledWith({ t: "self", muted: true });
  });
});
