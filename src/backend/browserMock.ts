import type { Channel } from "@tauri-apps/api/core";
import { mockIPC } from "@tauri-apps/api/mocks";
import type { MetricReport, RecordingReport, RecordingSummary } from "./recordings";
import type { AppUsage, LiveUpdate, SystemSample } from "./types";

const MEGABYTE = 1024 ** 2;
const GIGABYTE = 1024 ** 3;
const TOTAL_MEMORY = 32 * GIGABYTE;
const RECORDING_ID = Date.UTC(2026, 11, 12, 19, 30);

type MockApp = {
  name: string;
  color: string;
  processCount: number;
  processorPercent: number;
  megabytes: number;
  diskMegabytes: number;
  megabits: number;
  hasWindow: boolean;
};

const MOCK_APPS: MockApp[] = [
  mockApp("Photo Editor", "#1f6c94", 4, 11.4, 2310, 1.4, 0),
  mockApp("Web Browser", "#3b6fd4", 18, 6.8, 1840, 0.4, 4.2),
  mockApp("Code Editor", "#2b7cb8", 14, 3.2, 1120, 0.8, 0.1),
  mockApp("Space Game", "#7250b8", 2, 18.6, 3480, 12.5, 1.1),
  mockApp("Voice Chat", "#5a5fd0", 6, 2.1, 640, 0, 0.6),
  mockApp("Game Launcher", "#41576f", 8, 0.8, 530, 3.6, 0),
  mockApp("Music Player", "#2c8550", 5, 1.4, 412, 0.1, 1.2),
  mockApp("Antivirus", "#36785f", 1, 4.6, 288, 6.2, 0, false),
  mockApp("File Manager", "#a66a0c", 1, 0.6, 214, 0.2, 0),
  mockApp("Notes", "#b5532f", 4, 0.2, 156, 0, 0),
  mockApp("Search Indexer", "#7a6a53", 3, 1.9, 96, 2.8, 0, false),
  mockApp("Audio Service", "#8a5a86", 1, 0.4, 38, 0, 0, false),
];

function mockApp(
  name: string,
  color: string,
  processCount: number,
  processorPercent: number,
  megabytes: number,
  diskMegabytes: number,
  megabits: number,
  hasWindow = true,
): MockApp {
  return {
    name,
    color,
    processCount,
    processorPercent,
    megabytes,
    diskMegabytes,
    megabits,
    hasWindow,
  };
}

/** Runs the interface in a normal browser with made-up data: `bun run dev`. */
export function installBrowserMock() {
  const address = new URLSearchParams(window.location.search);
  window.startupData = {
    settings: {
      theme: address.get("theme") ?? "system",
      isShortcutEnabled: true,
      checksForUpdates: address.has("version"),
    },
    isAdministrator: true,
    startsWithWindows: false,
    alwaysAdministrator: false,
    canAlwaysBeAdministrator: true,
  };
  const version = address.get("version");
  // The router would read these as part of its own address.
  window.history.replaceState(null, "", `/${window.location.hash}`);
  mockIPC((command, payload) =>
    command === "plugin:app|version"
      ? version
      : answer(command, (payload ?? {}) as Record<string, unknown>),
  );
}

function answer(command: string, payload: Record<string, unknown>): unknown {
  switch (command) {
    case "subscribe_to_live_updates":
      return sendLiveUpdates(payload.channel as Channel<LiveUpdate>);
    case "load_app_icon":
      return drawIcon(String(payload.executablePath));
    case "list_services":
      return [
        { name: "Audio", displayName: "Windows Audio", processId: 3120, isRunning: true },
        { name: "Dhcp", displayName: "DHCP Client", processId: 2044, isRunning: true },
        { name: "Spooler", displayName: "Print Spooler", processId: null, isRunning: false },
      ];
    case "list_startup_apps":
      return [
        { name: "Voice Chat", command: "voice.exe", isEnabled: true, runsForAllUsers: false },
        { name: "Game Launcher", command: "games.exe", isEnabled: false, runsForAllUsers: true },
      ];
    case "list_recordings":
      return [createSummary(createReport())];
    case "load_recording":
      return createReport();
    default:
      return null;
  }
}

/** Starts with a minute of samples, so graphs are full right away. */
function sendLiveUpdates(channel: Channel<LiveUpdate>) {
  const start = Date.now();
  for (let second = -60; second <= 0; second++) {
    channel.onmessage(createUpdate(start + second * 1000));
  }
  setInterval(() => channel.onmessage(createUpdate(Date.now())), 1000);
  return null;
}

/** A changing value around 1. */
function wobble(milliseconds: number, offset: number) {
  const seconds = milliseconds / 1000;
  const slowWave = 0.2 * Math.sin(seconds / 6 + offset);
  const quickWave = 0.12 * Math.sin(seconds / 1.3 + offset * 3);
  const spikes = 0.1 * Math.sin(seconds * 2.4 + offset * 5);
  return 1 + slowWave + quickWave + spikes;
}

function createUpdate(milliseconds: number): LiveUpdate {
  return { sample: createSample(milliseconds), activeRecording: null };
}

function createSample(milliseconds: number): SystemSample {
  const apps = MOCK_APPS.map((app, index) => createApp(app, index, milliseconds));
  const sumOf = (read: (app: AppUsage) => number) =>
    apps.reduce((total, app) => total + read(app), 0);
  return {
    takenAtMilliseconds: milliseconds,
    apps,
    hasAppNetworkUsage: true,
    system: {
      processorPercent: sumOf((app) => app.processorPercent),
      graphicsPercent: 62 * wobble(milliseconds, 2),
      diskBytesPerSecond: sumOf((app) => app.diskBytesPerSecond),
      networkBitsPerSecond: sumOf((app) => app.networkBitsPerSecond),
      uptimeSeconds: 190_000,
      memory: {
        usedBytes: sumOf((app) => app.memoryBytes) + 8.4 * GIGABYTE,
        totalBytes: TOTAL_MEMORY - 0.3 * GIGABYTE,
        installedBytes: TOTAL_MEMORY,
        committedBytes: 27.1 * GIGABYTE,
        commitLimitBytes: 51.8 * GIGABYTE,
        cachedBytes: 6.2 * GIGABYTE,
        pagedPoolBytes: 0.8 * GIGABYTE,
        nonPagedPoolBytes: 0.7 * GIGABYTE,
      },
    },
  };
}

function createApp(app: MockApp, index: number, milliseconds: number): AppUsage {
  const usage = {
    processorPercent: app.processorPercent * wobble(milliseconds, index),
    memoryBytes: app.megabytes * MEGABYTE * (0.98 + 0.02 * wobble(milliseconds, index)),
    diskBytesPerSecond: app.diskMegabytes * MEGABYTE * wobble(milliseconds, index + 4),
    networkBitsPerSecond: app.megabits * 1_000_000 * wobble(milliseconds, index + 8),
  };
  const executableName = `${app.name.replace(" ", "")}.exe`;
  return {
    ...usage,
    id: executableName,
    name: app.name,
    executablePath: `C:\\Apps\\${executableName}`,
    hasWindow: app.hasWindow,
    graphicsPercent: usage.processorPercent / 2,
    processes: Array.from({ length: app.processCount }, (_, processIndex) => ({
      processId: 4000 + index * 400 + processIndex * 4,
      startedAt: "1",
      executableName,
      threadCount: 12,
      processorPercent: usage.processorPercent / app.processCount,
      memoryBytes: usage.memoryBytes / app.processCount,
      diskBytesPerSecond: usage.diskBytesPerSecond / app.processCount,
      networkBitsPerSecond: usage.networkBitsPerSecond / app.processCount,
    })),
  };
}

/** Draws the first letter on a coloured tile. */
async function drawIcon(executablePath: string) {
  const app = MOCK_APPS.find(({ name }) => executablePath.includes(name.replace(" ", "")));
  const canvas = new OffscreenCanvas(96, 96);
  const context = canvas.getContext("2d");
  if (!app || !context) {
    throw new Error("This app has no icon.");
  }
  context.fillStyle = app.color;
  context.roundRect(0, 0, 96, 96, 24);
  context.fill();
  context.fillStyle = "white";
  context.font = "700 60px sans-serif";
  context.textAlign = "center";
  context.textBaseline = "middle";
  context.fillText(app.name.charAt(0), 48, 52);
  return (await canvas.convertToBlob()).arrayBuffer();
}

function createMetric(typical: number, offset: number, highest = Number.POSITIVE_INFINITY) {
  const points = Array.from({ length: 180 }, (_, index) => {
    const loadingScreen = index % 60 < 8 ? 0.45 : 1;
    return Math.min(typical * loadingScreen * wobble(index * 1500, offset), highest);
  });
  const average = points.reduce((total, point) => total + point, 0) / points.length;
  return { points, average, peak: Math.max(...points) } satisfies MetricReport;
}

function createReport(): RecordingReport {
  return {
    id: RECORDING_ID,
    durationSeconds: 5_047,
    totalMemoryBytes: TOTAL_MEMORY - 0.3 * GIGABYTE,
    processorPercent: createMetric(58, 1, 100),
    graphicsPercent: createMetric(80, 2, 99),
    memoryBytes: createMetric(17 * GIGABYTE, 3, 22.4 * GIGABYTE),
    diskBytesPerSecond: createMetric(60 * MEGABYTE, 4),
    networkBitsPerSecond: createMetric(3_200_000, 5),
    apps: [
      {
        appId: "SpaceGame.exe",
        name: "Space Game",
        executablePath: "C:\\Apps\\SpaceGame.exe",
        joinedAfterSeconds: 0,
        processorPercent: createMetric(34, 6),
        memoryBytes: createMetric(6.1 * GIGABYTE, 7, 7.8 * GIGABYTE),
        graphicsPercent: createMetric(74, 8, 97),
        ioBytesPerSecond: createMetric(48 * MEGABYTE, 9),
        networkBitsPerSecond: createMetric(1_100_000, 10),
      },
      {
        appId: "VoiceChat.exe",
        name: "Voice Chat",
        executablePath: "C:\\Apps\\VoiceChat.exe",
        joinedAfterSeconds: 95,
        processorPercent: createMetric(2, 11),
        memoryBytes: createMetric(0.6 * GIGABYTE, 12),
        graphicsPercent: createMetric(1, 13),
        ioBytesPerSecond: createMetric(0.2 * MEGABYTE, 14),
        networkBitsPerSecond: null,
      },
    ],
  };
}

function createSummary(report: RecordingReport): RecordingSummary {
  return {
    id: report.id,
    durationSeconds: report.durationSeconds,
    appNames: report.apps.map((app) => app.name),
    peakProcessorPercent: report.processorPercent.peak,
    peakGraphicsPercent: report.graphicsPercent.peak,
    peakMemoryBytes: report.memoryBytes.peak,
    totalMemoryBytes: report.totalMemoryBytes,
  };
}
