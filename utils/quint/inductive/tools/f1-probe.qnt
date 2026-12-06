// F1 reachability probe: can the allocator-escape pre-shape be reached from
// initCompletion within the reduced instance's bound?
//
// The F1 witness pre-state (committed trace
// utils/quint/inductive/tools/witnesses/w-preclamp-state19.itf.json):
//   assetById: id1..id3 all kind="media" path="p1" (THREE records, one path!),
//              id4 media path="p3"; album row ABSENT; assetByPath p1->2 (one
//              rowed), p2->0, p3->0; nextFreeId = 5 (all of 1..4 present).
// The question: is any state satisfying the probe predicate REACHABLE?
// If yes  -> the IDS quotient needs a scope decision (or the model is unfaithful).
// If no   -> the row-ownership conjunct (every present record rowed to itself)
//            is inductive support and the escape is spurious.
//
// Run as an ordinary invariant with the negation trick: the probe holds while
// the shape is UNREACHED; a violation = the shape reached, with a witness trace.
module f1_probe {
  import pipeline_merged(
    PATHS = Set("p1", "p2", "p3"),
    HASHES = 0.to(1),
    SMALL = 0.to(2),
    SECOND_ROOT_PATHS = Set("p3"),
    SUBTREE_PAIRS = [{ src: "p1", dst: "p3" }],
  ).* from "../inductive-core"

  // The exact witness shape, as a state predicate over the model's tables.
  // Three-or-more present media records sharing one path, with at least one
  // path unrowed-to-its-record, and the album row absent.
  val f1PreShape: bool = (
    // album absent (the album slot is id 0 of the kind-split metadata table)
    (albumPayload.get(0).kind == "absent") and
    // duplicate-path records: exists a path claimed by >= 2 present records
    (PATHS.exists(p =>
      assetById.keys().filter(id =>
        assetById.get(id).kind == "media"
        and assetById.get(id).path == p
      ).size() >= 2))
  )

  // Relaxed variant (first diagnostic run): any duplicate-path-records state,
  // album presence not required. If even this is unreachable, the tight shape
  // is trivially unreachable and the duplicate-path claim itself fails first.
  val f1PreShapeRelaxed: bool = (
    PATHS.exists(p =>
      assetById.keys().filter(id =>
        assetById.get(id).kind == "media"
        and assetById.get(id).path == p
      ).size() >= 2)
  )

  action stepProbe: bool = stepCompletion
}
