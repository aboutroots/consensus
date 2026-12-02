# Consensus

A local desktop app (Linux, Windows) for narrowing a large folder of RAW photos down to a small
final set with other people: everyone picks independently and blind, then you compare, decide
together, and repeat on the shortlist. Photos never leave the disk and are never modified.


<img width="1612" height="916" alt="consensus" src="https://github.com/user-attachments/assets/dec5bde6-bc9d-4e14-8749-7b0667dde3bb" />


The domain vocabulary is in [`CONTEXT.md`](CONTEXT.md); the product spec is in
[`docs/prd.md`](docs/prd.md).

## Using it

1. **+ New Collection** and pick a folder. Every RAW file directly inside it (RAF, CR3, CR2, NEF,
   ARW, ORF, RW2, DNG) becomes a Photo of the Collection's *Original Negatives*.
2. **+ Add Pass**, then **+ Add Person** for everyone taking part. Every Pass also has *Together*.
3. Each Person opens their own name and decides, seeing only their own choices:
   double-click a photo, then `1` Keep, `2` Reject, `0` Clear, `←`/`→` step, `Esc` back to the grid.
4. **Results** compares everyone: *Everyone kept*, *Kept by anyone*, *Disagreements*, *Only …*.
   **Together** decides jointly while seeing each Person's marks.
5. Select photos (click, Ctrl/Shift+click, Ctrl+A), right-click, and **Create new pass…** to keep
   narrowing, or **Export** them as RAW copies or JPGs of at most 5 MB.

## Development

Requires Rust, Node.js and pnpm, plus the [Tauri prerequisites](https://tauri.app/start/prerequisites/)
for your platform.

```bash
pnpm install
pnpm tauri dev                                  # run the app
pnpm test                                       # frontend unit tests (vitest)
cargo test --manifest-path src-tauri/Cargo.toml # backend tests
pnpm exec vue-tsc --noEmit                      # type check
pnpm tauri build                                # installable bundle
```

Some backend tests decode a real RAW file from a git-ignored `demo_photos/` folder and are skipped
when it is empty.

Data lives in the per-user app data directory (`consensus.sqlite`) and generated thumbnails and
previews in the app cache directory, under the identifier `space.kraftartz.consensus`.
