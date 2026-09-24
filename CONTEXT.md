# Consensus

A local desktop tool in which several people independently, then jointly, narrow a large set of RAW photos down to a small final set.

## Photos and collections

**Photo**:
One RAW file on disk, identified by its path. The app only reads it and never modifies it.
_Avoid_: Image, asset, negative, file

**Collection**:
A named, ordered set of Photos that belong together, such as "Finland 2026". It holds no Decisions.
_Avoid_: Library, album, project, vault

**Original Negatives**:
The full set of Photos in a Collection.
_Avoid_: All photos, originals, source

## Passes

**Pass**:
One round of narrowing within a Collection, over a fixed, ordered subset of that Collection's Photos (its **input**). The input is hand-picked when the Pass is created and does not change afterwards.
_Avoid_: Review, selection pass, round, cull

**Participant**:
A named decision-maker within one Pass. It exists only in that Pass, is identified only by its name, and is not an account.
_Avoid_: User, member, reviewer

**Person**:
A Participant who is one human deciding alone, under Blind Mode.
_Avoid_: User

**Together**:
The Participant of every Pass that stands for all the Persons deciding jointly. It can see every other Participant's Decisions. "Together" is reserved and cannot be a Person's name.
_Avoid_: Joint, group, consensus participant

## Decisions

**Decision**:
One Participant's verdict on one Photo within one Pass: either **Kept** or **Rejected**. There is at most one per Participant, Photo and Pass.
_Avoid_: Result, vote, pick, rating

**Kept**:
The Decision that the Participant wants the Photo. The action is **Keep**.
_Avoid_: Chosen, selected, picked, yes

**Rejected**:
The Decision that the Participant does not want the Photo. The action is **Reject**.
_Avoid_: Passed, discarded, no

**Undecided**:
The state of a Photo that a given Participant has not decided on yet. **Clearing** a Decision returns the Photo to Undecided.
_Avoid_: Unreviewed, maybe, pending

**Reviewed**:
A Photo that has a Decision from the Participant in question.
_Avoid_: Done, seen

## Modes

**Mode**:
Which viewpoint a Pass is being worked in: a specific Person, Together, or Results.

**Blind Mode**:
The Mode of a Person. It shows only that Person's own Decisions and nothing derived from anyone else's. It is not enforced: anyone may open any Person.
_Avoid_: Private mode, solo mode

**Results**:
The Mode that shows every Participant's Decisions side by side, including Together's, to reveal agreement and disagreement. It records no Decisions.
_Avoid_: Reveal, compare, summary

## Working with sets

**Selection**:
A temporary set of Photos marked in the gallery (click, Ctrl/Shift+click) so an action can apply to all of them. It is unrelated to Decisions.
_Avoid_: Pick, choice

**Export**:
Writing a set of Photos to a folder outside the app, either as copies of the RAW files or as JPEGs rendered from them.
_Avoid_: Publish, save, download
