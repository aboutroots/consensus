import { createPinia, setActivePinia } from "pinia";
import { beforeEach, describe, expect, it, vi } from "vitest";

/** Photo ids whose generation has started, in start order; each resolves when `finish` is called. */
const started: number[] = [];
const finishers = new Map<number, () => void>();

vi.mock("@/api/images", () => ({
  photoImages: (id: number) =>
    new Promise((resolve) => {
      started.push(id);
      finishers.set(id, () => resolve({ thumbnail: `t${id}`, preview: `p${id}` }));
    }),
  photoMetadata: vi.fn(),
}));

const { useImagesStore } = await import("@/stores/images");

async function finish(id: number) {
  finishers.get(id)!();
  await new Promise((resolve) => setTimeout(resolve, 0));
}

describe("images store", () => {
  beforeEach(() => {
    setActivePinia(createPinia());
    started.length = 0;
    finishers.clear();
  });

  it("generates at most four Photos at a time", () => {
    useImagesStore().want([1, 2, 3, 4, 5, 6]);
    expect(started).toEqual([1, 2, 3, 4]);
  });

  it("serves the most recently wanted Photos first", async () => {
    const images = useImagesStore();
    images.want([1, 2, 3, 4, 5, 6]);
    images.want([9]);

    await finish(1);

    expect(started).toEqual([1, 2, 3, 4, 9]);
  });

  it("drops Photos that stopped being wanted before their turn", async () => {
    const images = useImagesStore();
    images.want([1, 2, 3, 4, 5, 6]);
    images.unwant([5]);

    await finish(1);

    expect(started).toEqual([1, 2, 3, 4, 6]);
  });

  it("never generates a Photo twice", async () => {
    const images = useImagesStore();
    images.want([1]);
    await finish(1);
    images.want([1]);

    expect(started).toEqual([1]);
    expect(images.urls[1]).toEqual({ thumbnail: "t1", preview: "p1" });
  });
});
