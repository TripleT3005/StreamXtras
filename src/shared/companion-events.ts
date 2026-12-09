import { isRecord } from "./json.ts";

// Types
export type CompanionEventListener = (data: unknown) => void;
export type ReconnectListener = () => void;

// Constants
const eventsPath = "/api/events";
const reconnectDelayMs = 2000;

// State
let isConnecting = false;
let isInterrupted = false;
const listeners = new Map<string, Set<CompanionEventListener>>();
const reconnectListeners = new Set<ReconnectListener>();

// Subscription
export function subscribeToCompanionEvent(eventName: string, listener: CompanionEventListener): () => void {
  connectOnce();
  let eventListeners = listeners.get(eventName);
  if (eventListeners === undefined) {
    eventListeners = new Set<CompanionEventListener>();
    listeners.set(eventName, eventListeners);
  }
  const subscribed = eventListeners;
  subscribed.add(listener);
  return () => subscribed.delete(listener);
}

// Events sent while the connection was down are lost, e.g. while the companion app restarts.
export function onCompanionReconnect(listener: ReconnectListener): () => void {
  connectOnce();
  reconnectListeners.add(listener);
  return () => reconnectListeners.delete(listener);
}

// Keeps a listener up to date with a state the companion app pushes as an event. After a
// reconnect, `refresh` fetches the state again; its result is dropped if a newer event came first.
export function subscribeToCompanionState<T>(
  eventName: string,
  read: (data: unknown) => T | null,
  refresh: () => Promise<T | null>,
  listener: (value: T) => void,
): () => void {
  let eventCount = 0;
  const stopEvents = subscribeToCompanionEvent(eventName, (data) => {
    const value = read(data);
    if (value !== null) {
      eventCount += 1;
      listener(value);
    }
  });
  const stopRefreshing = onCompanionReconnect(() => {
    const countAtStart = eventCount;
    void refresh().then((value) => {
      if (value !== null && eventCount === countAtStart) {
        listener(value);
      }
    });
  });
  return () => {
    stopEvents();
    stopRefreshing();
  };
}

// Connection
// A WebSocket instead of an EventSource: browsers allow only six HTTP/1.1 connections per host, and
// every open event stream keeps one, so a seventh overlay in OBS would not even load.
function connectOnce(): void {
  if (!isConnecting) {
    isConnecting = true;
    connect();
  }
}

function connect(): void {
  const socket = new WebSocket(`ws://${location.host}${eventsPath}`);
  socket.addEventListener("open", () => {
    if (isInterrupted) {
      isInterrupted = false;
      for (const listener of reconnectListeners) {
        listener();
      }
    }
  });
  socket.addEventListener("message", (event: MessageEvent<unknown>) => dispatch(event.data));
  socket.addEventListener("close", () => {
    isInterrupted = true;
    setTimeout(connect, reconnectDelayMs);
  });
}

function dispatch(raw: unknown): void {
  let message: unknown;
  try {
    message = typeof raw === "string" ? JSON.parse(raw) : null;
  } catch {
    return;
  }
  if (!isRecord(message) || typeof message["event"] !== "string") {
    return;
  }
  for (const listener of listeners.get(message["event"]) ?? []) {
    listener(message["data"]);
  }
}
