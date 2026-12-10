// Types
export type CompanionEventListener = (data: unknown) => void;
export type ReconnectListener = () => void;

// Constants
const eventsUrl = "/api/events";

// State
let source: EventSource | null = null;
let isInterrupted = false;
const listeners = new Map<string, Set<CompanionEventListener>>();
const reconnectListeners = new Set<ReconnectListener>();

// Subscription
export function subscribeToCompanionEvent(eventName: string, listener: CompanionEventListener): () => void {
  const eventSource = getSource();
  let eventListeners = listeners.get(eventName);
  if (eventListeners === undefined) {
    const created = new Set<CompanionEventListener>();
    listeners.set(eventName, created);
    eventSource.addEventListener(eventName, (event: MessageEvent<string>) => dispatch(created, event.data));
    eventListeners = created;
  }
  eventListeners.add(listener);
  return () => eventListeners.delete(listener);
}

// Events sent while the connection was down are lost, e.g. while the companion app restarts.
export function onCompanionReconnect(listener: ReconnectListener): () => void {
  getSource();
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

function getSource(): EventSource {
  if (source === null) {
    source = new EventSource(eventsUrl);
    source.addEventListener("error", () => {
      isInterrupted = true;
    });
    source.addEventListener("open", () => {
      if (isInterrupted) {
        isInterrupted = false;
        for (const listener of reconnectListeners) {
          listener();
        }
      }
    });
  }
  return source;
}

function dispatch(eventListeners: ReadonlySet<CompanionEventListener>, raw: string): void {
  let data: unknown;
  try {
    data = JSON.parse(raw);
  } catch {
    return;
  }
  for (const listener of eventListeners) {
    listener(data);
  }
}
