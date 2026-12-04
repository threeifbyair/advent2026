import Advent.Lib

namespace Advent.Aoc2026.Day02

def counts {α : Type} [BEq α] [Hashable α] (xs : List α) : Std.HashMap α Nat :=
  xs.foldl (init := {}) fun map x =>
    map.alter x fun
      | none => some 1
      | some n => some (n + 1)


def buildJourney (data : Char) : Nat :=
  match data with
  | 'r' => 0
  | 'o' => 1
  | 'y' => 2
  | 'g' => 3
  | 'b' => 4
  | 'v' => 5
  | _ => 6


partial def findNonzeroFrom (map : Std.HashMap Nat Nat) (start : Nat) : Option (Nat × Nat) :=
  let cleanMap := map.filter (fun _ v => v != 0)
  if cleanMap.isEmpty then none else
    match cleanMap[start]? with
    | some v => some (start, v)
    | none   => findNonzeroFrom cleanMap ((start + 5) % 6)

partial def processMap (initialMap : Std.HashMap Nat Nat) (sixes : Nat) (offset: Nat) : (Nat × Nat) :=
  -- Filter out any initial zeros so `map.size` strictly decreases on every erase
  let cleanMap := initialMap.filter (fun _ v => v != 0)

  let rec loop (map : Std.HashMap Nat Nat) (sixes : Nat) (offset: Nat) : (Nat × Nat) :=
    if map.isEmpty then
      (sixes, offset)
    else
      match findNonzeroFrom map offset with
      | none => (sixes, offset) -- Safety fallback if no nonzero values remain
      | some (newOffset, repeatCount) =>
        -- 1. Update state
        let newSixes := sixes + repeatCount - if newOffset > offset then 1 else 0
        -- 2. Delete the key so `map.size` decreases by 1
        let nextMap := map.erase newOffset
        loop nextMap newSixes newOffset

  loop cleanMap sixes offset

def runPuzzle  (data : List String) (args : Args): Except String String :=
  let journey := data[0]!.toList.map buildJourney

  let (sixes, offset) := if args.partTwo then
    processMap (counts journey) 0 0
  else
    journey.foldl (init := (0, 0)) fun (sixes, offset) x =>
      if x <= offset then (sixes + 1, x)
      else (sixes, x)


  let total := sixes * 6 + offset
  .ok s!"Total: {total}"

end Advent.Aoc2026.Day02
