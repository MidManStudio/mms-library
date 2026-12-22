# Holll Rules

These are the working rules. They are expected to change while the game is
tuned, and the engine keeps each rule in one place so a change stays small.

## Board

The board is 11 by 11 cells. The center row and the center column are narrow
lanes in the drawn board, but they are ordinary cells. The center cell is the
hole and nothing can stand on it.

Each side has 18 pieces on an L-shaped start edge:

- O holds the top row and the left column.
- X holds the right column and the bottom row.
- The middle cell of each edge stays empty.

The setup is the same after a half turn of the board, so neither side has a
positional edge. A coin flip decides who moves first.

## Turns and movement

- A turn moves one piece one step in any of eight directions.
- A piece cannot step onto a friendly piece.
- A piece cannot step onto the hole. It enters the hole with a separate action.

## Contact

A piece is in contact when an enemy piece stands in any of the eight cells next
to it. An enemy on its own start edge does not count. Contact only does two
things: it stops the piece from entering the hole, and it lets the enemy
capture it.

## Entering the hole

- Only a piece on a gate can enter. The gates are the four cells straight
  north, east, south, and west of the hole.
- A piece in contact cannot enter until the contact is gone.
- A piece that enters is scored and leaves the board for good.

## Capture

- Stepping onto an enemy piece captures it. The capturing piece takes the cell.
- A piece standing on its own start edge cannot be captured.
- The captured piece goes back to an empty cell on its owner's start edge. The
  owner chooses the cell, and places it before making their own move.
- If an enemy piece fills the last free start cell, the owner picks any empty
  cell on the outer ring instead.

## Winning

The match is a race. Before play, the players pick how many of their own pieces
have to enter the hole, from 1 to 18. First to that number wins. "All must go"
is the race to 18. Only a side's own pieces score for it, so a score above 18 is
impossible.

A player with no legal move passes. A pass is not allowed while any other move
exists.

## Open questions

- Stalls: both sides can camp next to the gates and nobody can enter. There is
  no draw or turn limit yet.
- Whether the owner of a captured piece should spend a move to place it, or
  place it for free as the engine does now.
- Whether pieces on their own start edge should be immune at all, or whether
  captured pieces should return to their original cells instead.
