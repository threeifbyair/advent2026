import Advent.Lib
import Std.Data.HashMap
import Std.Data.HashSet

namespace Advent.Ec2026.Day02

/-!
Each line is a space-separated list of comparisons like `4<3` or `2<5`, all between the same
set of numbers. Taken together, the comparisons describe one unbroken chain running from a
single highest number down to a single lowest one (e.g. `4<3 2<5 3>1 1>2 1<5` chains as
`4 3 2 1 5`, each number pointing at the one directly below it). Rebuilding that chain and
reading its digits off top-to-bottom as one number gives a line's checksum; the answer is the
sum of every line's checksum.
-/

/-- Parses `"a<b"` or `"a>b"` into `(bigger, smaller)`, whichever way the arrow points. -/
def parsePair (group : String) : Nat × Nat :=
  let isLess := group.contains '<'
  match (group.splitOn (if isLess then "<" else ">")).filterMap String.toNat? with
  | [a, b] => if isLess then (b, a) else (a, b)
  | _ => (0, 0)

/--
Folds the parsed pairs into:
- `next`, a map from each number to the set of numbers directly below it in the chain;
- `seen`, every number that appears anywhere;
- `hasParent`, every number that appears as somebody's "smaller" half.

The one number in `seen` missing from `hasParent` is never pointed at by anything else, so it
must be the top of the chain.
-/
def buildRelations (pairs : List (Nat × Nat)) :
    Std.HashMap Nat (Std.HashSet Nat) × Std.HashSet Nat × Std.HashSet Nat :=
  pairs.foldl
    (fun (next, seen, hasParent) (bigger, smaller) =>
      let next := next.insert bigger ((next.getD bigger ∅).insert smaller)
      (next, seen.insert bigger |>.insert smaller, hasParent.insert smaller))
    (∅, ∅, ∅)

def findTop (seen hasParent : Std.HashSet Nat) : Nat :=
  (seen.toList.filter (fun n => !hasParent.contains n)).headD 0

/--
Walks down from `cur` through `next`, trying each available step and backtracking on dead
ends, until it has assembled a chain of the required `remaining` further links. A plain
"always pick the only option" walk would be enough for this puzzle's chains, but written this
way it stays correct even if a number ever had more than one candidate successor.
-/
partial def findChain (next : Std.HashMap Nat (Std.HashSet Nat)) (cur remaining : Nat) :
    Option (List Nat) :=
  match remaining with
  | 0 => some [cur]
  | remaining + 1 =>
    (next.getD cur ∅).toList.findSome? fun step =>
      (findChain next step remaining).map (cur :: ·)

/-- Reads a chain's numbers off top-to-bottom as one base-10 number, e.g. `[4, 3, 2, 1, 5] ↦ 43215`. -/
def chainChecksum (chain : List Nat) : Nat :=
  chain.foldl (fun acc d => acc * 10 + d) 0

def lineChecksum (line : String) : Nat :=
  let pairs := (line.splitOn " ").filter (· ≠ "") |>.map parsePair
  let (next, seen, hasParent) := buildRelations pairs
  let top := findTop seen hasParent
  match findChain next top (seen.size - 1) with
  | some chain => chainChecksum chain
  | none => 0

def runPuzzle (data : List String) (_args : Args) : Except String String :=
  let total := (data.filter (· ≠ "")).map lineChecksum |>.sum
  .ok s!"Total: {total}"

end Advent.Ec2026.Day02
