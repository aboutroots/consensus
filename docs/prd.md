# Product Requirements — Consensus

## 1. Summary

A local desktop app for browsing large sets of RAW photos and narrowing them down together with other people.

The motivating case: about 1,000 vacation photos. Each person independently picks favourites, the picks are combined, the smaller set is reviewed together, and the group ends with a final selection of about 100 photos (and perhaps about 20 for a blog).

```
1,000 → independent picks → ~150–200 → joint review → ~100 → ~20
```

The app is a fast browse-and-decide tool, not a Lightroom replacement. It does no editing, cataloguing or publishing.

## 2. Platform and hard constraints

| Constraint | Requirement |
|---|---|
| Platforms | Linux and Windows desktop (Tauri) |
| Storage | Photos stay on the local disk. Nothing is uploaded. |
| Originals | Original RAW files are never modified. |
| RAW decoding | Done in-process by a native RAW decoding library. |
| Accounts | None. No authentication, no global users. |

## 3. Domain model

### 3.1 Hierarchy

```
Collection                      e.g. "Finland 2026"          (unlimited)
├── Original Negatives          all source photos, e.g. 1,000
└── Pass                        e.g. "Pass 1 — First Cull"   (unlimited per collection)
    ├── Person                  one per participant           (unlimited per pass, removable)
    ├── Together                joint, non-blind participant
    └── Results                 comparison / reveal mode
```

- **Collection**: a named set of references to photos on disk. It never copies files.
- **Original Negatives**: the full set of source photos of a collection. Every collection has exactly one.
- **Pass**: one round of narrowing. Every pass belongs to exactly one collection. A collection has any number of passes. A pass contains a hand-picked subset of that collection's photos (see §4, step 7).
- **Participant (Person)**: a name string (e.g. "Micha", "Edytka", "Leon"). It exists only within a pass. The app must not assume two participants.
- **Together**: a built-in participant of every pass that represents the group deciding jointly. It records decisions exactly like a person, but is not blind.
- **Mode**: how the pass is being viewed right now: a specific person (blind), Together, or Results.

### 3.2 Decisions

A decision belongs to **pass + photo + participant**, where Together counts as a participant. The same photo can have different decisions from different participants.

The decision has three states:

| State | UI label | Meaning |
|---|---|---|
| kept | Kept (action: Keep) | Participant wants the photo |
| rejected | Rejected (action: Reject) | Participant does not want the photo |
| undecided | Undecided | Not decided yet (default). Clearing a decision returns the photo to this state. |

There is **no "maybe"** and **no rating**. Use the names in `CONTEXT.md`. Never use "chosen", "passed" or "selected" for decisions: "passed" clashes with **Pass**, and "selected" clashes with multi-select.

Decisions are durable. Creating a new pass from earlier results never alters the earlier decisions.

### 3.3 Storage

All app data lives in the per-user app data directory (`~/.local/share/consensus` on Linux, `%APPDATA%\consensus` on Windows):
- one SQLite database holding the tables below
- a thumbnail cache folder

The app writes nothing into photo folders.

```sql
photos            (id, path UNIQUE, filename, width, height, date_taken, created_at)
collections       (id, name, created_at)
collection_photos (collection_id → collections, photo_id → photos, position,
                   PRIMARY KEY (collection_id, photo_id))
passes            (id, collection_id → collections, name, created_at)
pass_photos       (pass_id → passes ON DELETE CASCADE, photo_id → photos, position,
                   PRIMARY KEY (pass_id, photo_id))
pass_participants (id, pass_id → passes ON DELETE CASCADE, name,
                   UNIQUE (pass_id, name))
decisions         (pass_id → passes, participant_id → pass_participants ON DELETE CASCADE,
                   photo_id → photos, decision CHECK (decision IN ('kept', 'rejected')),
                   UNIQUE (pass_id, participant_id, photo_id))
```

Invariants:
- **Pass input**: every photo in `pass_photos` is also in `collection_photos` for the pass's collection.
- **Together**: every pass has exactly one participant named `Together`, created with the pass. "Together" is a reserved name, so a person cannot be given it.
- **Undecided has no row**: an undecided photo simply has no `decisions` row, and clearing a decision deletes the row.
- **Removing a participant** deletes that participant's row and, through the cascade, their decisions in that one pass. Nothing outside that pass is affected, including a participant with the same name in another pass or collection.

## 4. Workflow

1. **Open photos.** The user picks a folder of RAW files and creates a collection. Its Original Negatives list every photo in the folder.
2. **Create a pass.** "+ Add Pass" under the collection.
3. **Add participants.** "+ Add Person" inside the pass. People can be removed.
4. **Independent (blind) review.** Each person opens their own node and decides on every photo. See §5.1.
5. **Together.** The participants sit together and decide jointly. See §5.2.
6. **Results.** The Results node reveals and compares all decisions, including Together's. See §5.3.
7. **Next pass.** The user multi-selects photos in a gallery view, then right-clicks and picks **Create new pass**. The new pass contains exactly those photos, and the cycle repeats.
8. **Export.** The final photos are exported to a folder. See §6.4.

## 5. Modes

### 5.1 Person (Blind Mode)

- The active person sees **only their own** decisions.
- **Nothing** may reveal other participants' decisions, directly or indirectly. That rules out:
  - their kept/rejected counts
  - overlap counts or "N people kept this"
  - their colours or markers on photos
  - any visual difference caused by someone else's decision
- Participant colours are hidden entirely in this mode.
- The goal is that one person's choices cannot influence another's.
- Blind mode is an honour system. Nothing stops a person from opening someone else's node, and the app does not need to prevent it. What it must guarantee is that a person's own view never shows other people's decisions.

### 5.2 Together (joint review)

- Together behaves like one more participant: it has its own kept / rejected / undecided decision per photo.
- Unlike a person, it is not blind. Together can see every participant's decisions.
- The target speed is two people going through ~170 photos without fighting the interface.

### 5.3 Results (reveal / comparison)

- Shows each participant's decision side by side (Together included), and makes agreement and disagreement obvious at a glance:

  ```
            Micha  Edytka
  IMG_001     ✓      ✓
  IMG_002     ✓
  IMG_003            ✓
  ```

- Candidate views: everyone kept it, kept by me, kept by someone else, only <person>, disagreements, all.
- Participant colours are allowed here.
- The filters here make it quick to hand-pick the input of the next pass. For example: filter to "kept by anyone", select all, then **Create new pass**.

## 6. Screens

### 6.1 App shell (shared by all screens)

- **Top bar**: app name on the left, then the breadcrumb `Collection / Pass / Mode`, then key bindings on the right. Nothing else.
- **Sidebar**: the collection → pass → person/Together/Results tree from §3.1, with these buttons:
  - "+ Add Person" in each pass
  - "+ Add Pass" in each collection
  - "+ New Collection" at the bottom
- **Bottom status bar**.

### 6.2 Gallery

From top to bottom:

1. **Stats line**: "N of M photos reviewed", then kept / rejected / undecided counts.
2. **Progress bar**: segmented by kept / rejected / undecided / remaining.
3. **Filter tabs**: All, Kept, Rejected, Undecided, each with a count. There is also a thumbnail size toggle (sm / md / lg) and a "Full Preview" action.
4. **Photo grid**: dense and fast-scrolling. Each card shows only the thumbnail, the filename and the index, in one of three styles:
   - kept: green checkmark and green border
   - undecided: plain card
   - rejected: "×" label and dimmed image

   The cards carry no EXIF data.

**Multi-select and context menu.** Photos in the grid can be multi-selected (click, Ctrl/Shift+click, select all). Right-clicking a selection opens a context menu with:
- **Create new pass**: a new pass in the same collection containing the selected photos
- **Export…**: see §6.4

Multi-select here is separate from decisions: selecting a photo does not keep it.

### 6.3 Preview (single-photo review)

- Same top bar and sidebar as the Gallery, plus the Gallery's stats/progress strip without filters.
- A large image with zoom and a minimal EXIF pill.
- **Decision bar**: Keep (`1`), Reject (`2`), a Clear button that returns the photo to undecided, and previous/next.
- A filmstrip underneath, using the same card styles as the Gallery.
- The viewer should feel like a continuation of the Gallery, not a separate app. Getting back to the Gallery must be one action.

### 6.4 Export

Exports a set of photos (typically a multi-select from §6.2) to a folder the user picks. There are two formats:

| Format | What happens |
|---|---|
| RAW | The original files are copied, byte for byte, from their source location into the destination folder. |
| JPG | Each RAW file is decoded and written as a JPEG into the destination folder. |

In both cases the originals are left untouched.

- **JPG size**: each JPEG uses the highest quality and resolution that keeps the file at or under **5 MB**.
- **Name collisions**: when a file with the same name already exists in the destination, the user is asked per file whether to overwrite, skip or keep both (renamed). The prompt also offers "apply to all remaining", as file managers do.

## 7. Interaction and performance

Throughput is the main goal. The loop is: browse → decide → next → decide → next. Every unnecessary click matters.

| Action | Key |
|---|---|
| Keep / choose | `1` |
| Reject / pass | `2` |
| Clear decision | `0` |
| Previous / next photo | `←` / `→` |

- Every action has a keyboard shortcut. Mouse use is optional.
- Thumbnails are cached and load smoothly while scrolling hundreds of photos.
- The photos next to the current one are preloaded, so moving between photos feels instant.

## 8. Visual direction

- The app should feel calm, focused, fast and photographic. It should look like a desktop app and slightly premium without being flashy. Dark greyish.
- **Minimal: only what the program needs to function. No fluff.** Photos get most of the visual attention.
- Avoid:
  - SaaS dashboards
  - piles of cards
  - big rounded components
  - hero sections
  - heavy gradients
  - "AI assistant" aesthetics
  - colourful chrome

## 9. Out of scope

- Editing or developing RAW files; writing sidecars or metadata to the originals
- Uploading, syncing or cloud storage. Export writes only to a local folder.
- Accounts, authentication, permissions
- "Maybe" state, star ratings
- Portfolio / blog as special collection types. They are just passes.

## 10. Current implementation status (2026-09-24)

The Gallery and Preview screens are built from the final design iteration as **static UI with hardcoded data**. None of the following exists yet:

- a Rust backend (folder scanning, RAW decoding, thumbnails)
- persistence
- a Pinia store
- routing between people / Together / Results
- keyboard handling
- hiding other people's decisions in blind mode
- multi-select, the context menu, and Create new pass
- the Clear decision button
- export

Known gaps between the code and this document:

- The sidebar shows every person's count (e.g. "84 / 100") while a person's node is active. That breaks blind mode (§5.1).
- The UI labels still say "Chosen", "Passed" and "Selection Pass", and component titles say "Asset". They should use the `CONTEXT.md` terms.
- The filmstrip has no active-photo highlight or click-to-select (dropped in `925337f`).
- The window config uses macOS-only options (`trafficLightPosition`) although the target platforms are Linux and Windows.
