import assert from "node:assert/strict";
import { afterEach, describe, test } from "node:test";
import { MAX_UPLOAD_BYTES, MediaLibrary, UnsupportedFormatError } from "../../src/settings/media-library.ts";
import { HttpStatusError, UnexpectedAnswerError } from "../../src/shared/http.ts";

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

  test("reports an unsupported format with the formats the companion app accepts", async () => {
    answerWith(() => Response.json({ error: "unsupportedFormat", formats: ["PNG", "MP4"] }, { status: 415 }));
    await assert.rejects(
      new MediaLibrary().upload(fileOfSize(1)),
      (error: unknown) => error instanceof UnsupportedFormatError && error.formats.join(", ") === "PNG, MP4",
    );
  });

  test("reports other failures with the status", async () => {
    answerWith(() => new Response("broken", { status: 500 }));
    await assert.rejects(new MediaLibrary().upload(fileOfSize(1)), (error: unknown) => error instanceof HttpStatusError && error.status === 500);
  });

  test("reports an answer without the stored file as unexpected", async () => {
    answerWith(() => Response.json({ stored: true }, { status: 201 }));
    await assert.rejects(new MediaLibrary().upload(fileOfSize(1)), (error: unknown) => error instanceof UnexpectedAnswerError);
  });
});

describe("media deletion", () => {
  test("reports a failed deletion with the status", async () => {
    answerWith(() => new Response("broken", { status: 500 }));
    await assert.rejects(new MediaLibrary().remove("clip.mp4"), (error: unknown) => error instanceof HttpStatusError && error.status === 500);
    assert.deepEqual(requests, ["/api/media/clip.mp4"]);
  });
});
