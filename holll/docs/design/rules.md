# Holll Rules

These are the working rules. They are expected to change while the game is
tuned.

## Board

The board is 11 by 11 cells. The center cell is the hole and nothing can stand on
it. The four cells straight north, east, south, and west of it are the gates.

Each side has 18 pieces on an L-shaped start edge:

- O holds the top row and the left column.
- X holds the right column and the bottom row.
- The middle cell of each edge stays empty.

A coin flip decides who moves first.

## Turns and movement

- A turn moves one piece one step in any of eight directions.
- A piece cannot step onto a friendly piece or onto the hole.

## Contact

A piece is in contact when an enemy stands in any of the eight cells next to it.
An enemy on its own start edge does not count. Contact stops the piece from
entering the hole, and it lets the enemy capture it.

## Entering the hole

- Only a piece on a usable gate can enter. The rule set decides which gates are
  usable.
- A piece in contact cannot enter.
- A piece that enters is scored and leaves the board for good.

## Capture

- Stepping onto an enemy piece captures it. The capturing piece takes the cell.
- A piece standing against any edge of the board cannot be captured.
- The owner places the captured piece on an empty cell of their start edge before
  their own move.
- If enemy pieces fill the last free start cells, the outer ring is used.

## Winning

The match is a race to a number of pieces chosen before play, from 1 to 18.

**Stall limit.** When the limit passes in moves with nobody scoring, the match is
called: the side with more pieces in the hole wins, and equal scores are a draw.
The limit is 120 moves by default, or 60, or off.

A player with no legal move passes.

## Rule sets

The setup screen picks one.

| Rule set | Usable gates | Opening |
| --- | --- | --- |
| Far gates (default) | O uses south and east, X uses north and west | The second player's first turn has two moves |
| Turning gate | One open gate, turning clockwise after every move | One move each |
| Random gate | One open gate, jumping to another gate after every move | One move each |
| Classic | All four | One move each |

In a two-move turn, a capture ends the turn.

With a turning gate and players taking turns, each side mostly sees the same two
opposite gates on its own turns. A pass or a two-move turn would change which
two.
