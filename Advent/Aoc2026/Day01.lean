import Advent.Lib

namespace Advent.Aoc2026.Day01

def counts {α : Type} [BEq α] [Hashable α] (xs : List α) : Std.HashMap α Nat :=
  xs.foldl (init := {}) fun map x =>
    map.alter x fun
      | none => some 1
      | some n => some (n + 1)

def runPuzzle  (data : List String) (args : Args): Except String String :=
  let frequencies := (data.filter (· ≠ "")).map (·.toNat?.getD 0)
  let freq_counts := counts frequencies

  let cmp : (Nat × Nat) → (Nat × Nat) → Bool :=
    if args.partTwo then
      fun a b => a.2 < b.2
    else
      fun a b => a.2 > b.2


  let freq_vector := freq_counts.toArray.qsort cmp
  match freq_vector.toList with
  | (a, _) :: (b, _) :: (c, _) :: _ =>
    let total := a * b * c
    .ok s!"Total: {total}"
  | _ =>
    .error "Need at least 3 distinct items"

end Advent.Aoc2026.Day01
