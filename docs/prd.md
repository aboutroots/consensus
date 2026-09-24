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
└── Selection Pass              e.g. "Pass 1 — First Cull"   (unlimited per collection)
    ├── Person                  one per participant           (unlimited per pass, removable)
    ├── Together                joint review mode
    └── Results                 comparison / reveal mode
```

- **Collection**: a named set of references to photos on disk. It never copies files.
- **Original Negatives**: the full set of source photos of a collection. Every collection has exactly one.
- **Selection Pass**: one round of narrowing. A collection has any number of passes, and a pass works on a subset of the collection's photos.
- **Participant (Person)**: a name string (e.g. "Micha", "Edytka", "Leon"). It exists only within a pass. The app must not assume two participants.
- **Mode**: how the pass is being viewed right now: a specific person (blind), Together, or Results.

### 3.2 Decisions

A decision belongs to **pass + photo + participant**. The same photo can have different decisions from different participants.

The decision has three states:

| State | UI label | Meaning |
|---|---|---|
| chosen | Chosen / Keep | Participant wants the photo |
| passed | Passed / Reject | Participant does not want the photo |
| undecided | Undecided | No decision yet (default) |

There is **no "maybe"** and **no rating** in scope. The UI must not depend on them, but the model should not make them impossible to add later.

Decisions are durable. Creating a new pass from earlier results never alters the earlier decisions.

## 4. Workflow

1. **Open photos.** The user picks a folder of RAW files and creates a collection. Its Original Negatives list every photo in the folder.
2. **Create a pass.** "+ Add Selection Pass" under the collection.
3. **Add participants.** "+ Add Person" inside the pass. People can be removed.
4. **Independent (blind) review.** Each person opens their own node and decides on every photo. See §5.1.
5. **Results.** Once everyone is done, the Results node reveals and compares all decisions. See §5.3.
6. **Together.** The participants sit together and decide jointly. See §5.2.
7. **Next pass.** A new pass is built from a subset of the previous one, for example the union of everyone's chosen photos, and the cycle repeats.

## 5. Modes

### 5.1 Person (Blind Mode)

- The active person sees **only their own** decisions.
- **Nothing** may reveal other participants' decisions, directly or indirectly. That rules out:
  - their chosen/passed counts
  - overlap counts or "N people chose this"
  - their colours or markers on photos
  - any visual difference caused by someone else's decision
- Participant colours are hidden entirely in this mode.
- The goal is that one person's choices cannot influence another's.

### 5.2 Together (joint review)

- There is no blinding. Participants decide jointly, one decision per photo.
- The target speed is two people going through ~170 photos without fighting the interface.

### 5.3 Results (reveal / comparison)

- Shows each participant's decision side by side, and makes agreement and disagreement obvious at a glance:

  ```
            Micha  Edytka
  IMG_001     ✓      ✓
  IMG_002     ✓
  IMG_003            ✓
  ```

- Candidate views: everyone chose it, chosen by me, chosen by someone else, only <person>, disagreements, all.
- Participant colours are allowed here.
- Results is where a subset gets turned into the next pass (e.g. "union": every photo chosen by at least one person; 100 + 100 picks with 30 in common gives 170).

## 6. Screens

### 6.1 App shell (shared by all screens)

- **Top bar**: app name on the left, then the breadcrumb `Collection / Pass / Mode`, then key bindings on the right. Nothing else.
- **Sidebar**: the collection → pass → person/Together/Results tree from §3.1, with these buttons:
  - "+ Add Person" in each pass
  - "+ Add Selection Pass" in each collection
  - "+ New Collection" at the bottom
- **Bottom status bar**.

### 6.2 Gallery

From top to bottom:

1. **Stats line**: "N of M photos reviewed", then chosen / passed / undecided counts.
2. **Progress bar**: segmented by chosen / passed / undecided / remaining.
3. **Filter tabs**: All, Chosen, Passed, Undecided, each with a count. There is also a thumbnail size toggle (sm / md / lg) and a "Full Preview" action.
4. **Photo grid**: dense and fast-scrolling. Each card shows only the thumbnail, the filename and the index, in one of three styles:
   - chosen: green checkmark and green border
   - undecided: plain card
   - passed: "×" label and dimmed image

   The cards carry no EXIF data.

### 6.3 Preview (single-photo review)

- Same top bar and sidebar as the Gallery, plus the Gallery's stats/progress strip without filters.
- A large image with zoom and a minimal EXIF pill.
- **Decision bar**: Keep (`1`) and Reject (`2`), plus previous/next.
- A filmstrip underneath, using the same card styles as the Gallery.
- The viewer should feel like a continuation of the Gallery, not a separate app. Getting back to the Gallery must be one action.

## 7. Interaction and performance

Throughput is the main goal. The loop is: browse → decide → next → decide → next. Every unnecessary click matters.

| Action | Key |
|---|---|
| Keep / choose | `1` |
| Reject / pass | `2` |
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
- Uploading, syncing or cloud storage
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
- blind-mode enforcement

Known gaps between the code and this document:

- The sidebar shows every person's count (e.g. "84 / 100") while a person's node is active. That breaks blind mode (§5.1).
- The code calls the chosen state `"kept"` on photos but "Chosen" in the stats and filters. §3.2 should become the single vocabulary.
- The filmstrip has no active-photo highlight or click-to-select (dropped in `925337f`).
- The window config uses macOS-only options (`trafficLightPosition`) although the target platforms are Linux and Windows.

## Open questions

1. **Pass input**: what does a new pass contain? Options include the union of the previous pass's chosen photos, the Together keeps, or a subset picked by hand in Results. And can a pass be built from Original Negatives directly?
2. **Together vs. Results**: are Together decisions a separate decision layer (like an extra participant), and does Results compare them alongside the individual ones? What order are the two meant to happen in?
3. **Blind-mode trust**: with no accounts, anyone can click another person's node. Is an honour system enough, or should the app warn or confirm before a person's decisions are shown to someone else?
4. **Undoing a decision**: how does a photo return to undecided? Pressing the same key again, or a dedicated key?
5. **Getting the result out**: how do the final ~20 photos leave the app? Copy/export files, a filename list, or nothing (out of scope)?
6. **App data location**: where are the decisions and the thumbnail cache stored? Per collection next to the photos, or in the app data directory?
