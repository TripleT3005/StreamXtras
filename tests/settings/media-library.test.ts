import assert from "node:assert/strict";
import { afterEach, describe, test } from "node:test";
import { MAX_UPLOAD_BYTES, MediaLibrary } from "../../src/settings/media-library.ts";

// Fake fetch
const originalFetch = globalThis.fetch;
const requests: string[] = [];

function answerWith(response: () => Response): void {
  globalThis.fetch = (input: string | URL | Request): Promise<Response> => {
    requests.push(String(input));
    return Promise.resolve(response());
  };
}

function stored(): Response {
  return Response.json({ file: "clip.mp4", value: "media/clip.mp4", kind: "video" }, { status: 201 });
}

function fileOfSize(size: number): File {
  return { name: "clip.mp4", size } as File;
}

afterEach(() => {
  globalThis.fetch = originalFetch;
  requests.length = 0;
});

// Tests
describe("media uploads", () => {
  test("refuses files above the limit without sending them", async () => {
    answerWith(stored);
    await assert.rejects(new MediaLibrary().upload(fileOfSize(MAX_UPLOAD_BYTES + 1)), { message: "File too large" });
    assert.equal(requests.length, 0);
  });

  test("sends files up to the limit", async () => {
    answerWith(stored);
    const file = await new MediaLibrary().upload(fileOfSize(MAX_UPLOAD_BYTES));
    assert.equal(file.value, "media/clip.mp4");
    assert.equal(requests[0], "/api/media?name=clip.mp4");
  });

  test("reports a 413 answer as a file that is too large", async () => {
    answerWith(() => new Response("Request too large", { status: 413 }));
    await assert.rejects(new MediaLibrary().upload(fileOfSize(1)), { message: "File too large" });
  });
});
