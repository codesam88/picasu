//! Contract parity between the mounted Rocket routes and the public `OpenAPI`
//! spec.
//!
//! The spec is generated from two things that are not the runtime route table:
//! `#[utoipauto(paths = …)]` in `crate::openapi` collects every
//! `#[utoipa::path]` annotation under `backend/src/router`, and the
//! `generate_*_routes()` helpers decide which groups `build_rocket()` mounts. A
//! handler can therefore be mounted and documented nowhere (or documented and no
//! longer mounted) without any build or test failure. These tests compare the two
//! views of the API directly.
//!
//! `--check-openapi` is the load-bearing route-set check: it runs the same
//! comparison over the mount table of a build configured like the shipped one,
//! against the committed document. What is here is the self-check half — the
//! same comparisons, over a test build's route table, so that a refactor which
//! emptied a comparison fails a named test instead of turning the gate into a
//! no-op that still reports success.
//!
//! Anything intentionally outside the documented contract is listed in
//! [`is_outside_contract`] with a reason, so adding an undocumented route is a
//! deliberate, reviewable act rather than an omission.
//!
//! The document is also checked against the source it was generated from — the
//! handler behind each operation, the signature behind a parameter's `required`,
//! the status behind a redirect, the vocabulary behind the global tags.
//! Generation copies those facts across without comparing them, so a copy that
//! drifted would fail neither route-set check above nor `openapi-sanity`, which
//! checks annotations and not the document.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{MutexGuard, OnceLock};

use openapi_sanity::{HandlerSummary, TreeReport, scan_source_root, vocabulary};
use rocket::http::Method;

use crate::error::{AppError, ErrorKind};
use crate::openapi_public::{is_test_only_path, public_json};
use crate::spec_path::to_spec_path;
use crate::tests::bootstrap::{TEST_ENV, TEST_SERIAL_GUARD, build_test_rocket};

/// A mounted route or a documented operation, as a comparable identity.
type Operation = (Method, String);

/// Parse a spec method key. `Method` has no fallible parser, and an unknown
/// verb should fail the gate rather than be skipped.
fn spec_method(key: &str) -> Method {
    match key.to_ascii_lowercase().as_str() {
        "get" => Method::Get,
        "post" => Method::Post,
        "put" => Method::Put,
        "delete" => Method::Delete,
        other => panic!("spec declares unsupported HTTP method {other}"),
    }
}

/// Every route mounted on the application, in spec path form.
fn mounted_operations() -> HashSet<Operation> {
    build_test_rocket()
        .routes()
        .map(|route| (route.method, to_spec_path(&route.uri.to_string())))
        .collect()
}

/// Every operation in the public spec, in spec path form.
fn documented_operations() -> HashSet<Operation> {
    let spec: serde_json::Value =
        serde_json::from_str(&public_json()).expect("public spec must be valid JSON");
    let paths = spec["paths"].as_object().expect("spec paths object");
    let mut operations = HashSet::new();
    for (path, item) in paths {
        for method in item.as_object().expect("path item object").keys() {
            operations.insert((spec_method(method), path.clone()));
        }
    }
    operations
}

/// Mounted routes that are deliberately absent from the documented contract.
fn is_outside_contract(operation: &Operation) -> bool {
    let (method, path) = operation;
    // Test-only probes: registered only in test builds, enabled only by the
    // test bootstrap, and stripped from the public spec on purpose.
    if is_test_only_path(path) {
        return true;
    }
    // Static file server for the built frontend. It serves bytes, not API
    // operations, so it carries no OpenAPI operation.
    *method == Method::Get && path.starts_with("/assets")
}

/// Mounted routes that are in scope of the contract but not documented.
fn undocumented_routes(mounted: &HashSet<Operation>, documented: &HashSet<Operation>) -> String {
    render(
        &mounted
            .difference(documented)
            .filter(|operation| !is_outside_contract(operation))
            .cloned()
            .collect(),
    )
}

/// Operations in the spec that no route serves any more.
fn stale_operations(documented: &HashSet<Operation>, mounted: &HashSet<Operation>) -> String {
    render(&documented.difference(mounted).cloned().collect())
}

/// `operationId` values claimed by more than one path.
fn duplicate_operation_ids(spec: &serde_json::Value) -> Vec<String> {
    let mut seen: HashMap<&str, &str> = HashMap::new();
    let mut duplicates = Vec::new();
    for (path, item) in spec["paths"].as_object().expect("spec paths object") {
        for operation in item.as_object().expect("path item object").values() {
            let id = operation["operationId"]
                .as_str()
                .expect("every operation declares an operationId");
            if let Some(previous) = seen.insert(id, path) {
                duplicates.push(format!("{id}: {previous} and {path}"));
            }
        }
    }
    duplicates.sort_unstable();
    duplicates
}

fn render(operations: &HashSet<Operation>) -> String {
    let mut lines: Vec<String> = operations
        .iter()
        .map(|(method, path)| format!("{method} {path}"))
        .collect();
    lines.sort_unstable();
    lines.join("\n")
}

/// Guards against a scenario mutating `APP_CONFIG` or wiping the data path while
/// the route table is read.
fn lock_state() -> MutexGuard<'static, ()> {
    let _ = &*TEST_ENV;
    TEST_SERIAL_GUARD
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[test]
fn every_mounted_route_is_documented() {
    let _guard = lock_state();
    let mounted = mounted_operations();
    let documented = documented_operations();

    let undocumented = undocumented_routes(&mounted, &documented);

    assert!(
        undocumented.is_empty(),
        "mounted routes missing from the public spec:\n{undocumented}\n\
         Fix: add a `#[utoipa::path]` annotation to the handler. \
         `#[utoipauto(paths = …)]` already scans all of `backend/src/router`."
    );
}

#[test]
fn every_spec_operation_is_mounted() {
    let _guard = lock_state();
    let stale = stale_operations(&documented_operations(), &mounted_operations());

    assert!(
        stale.is_empty(),
        "operations documented in the public spec but not mounted:\n{stale}\n\
         Fix: the route was renamed or removed — regenerate the spec with \
         `just openapi-gen` and review the diff."
    );
}

#[test]
fn operation_ids_are_unique() {
    let _guard = lock_state();
    let spec: serde_json::Value =
        serde_json::from_str(&public_json()).expect("public spec must be valid JSON");

    let duplicates = duplicate_operation_ids(&spec);
    assert!(
        duplicates.is_empty(),
        "duplicate operationIds break generated client method names:\n{}",
        duplicates.join("\n")
    );
}

/// Keeps the exclusion list honest: an entry that no longer matches a mounted
/// route is dead configuration, and a documented route that is still excluded
/// means the exclusion is hiding real API surface.
#[test]
fn contract_exclusions_match_mounted_routes() {
    let _guard = lock_state();
    let mounted = mounted_operations();
    let documented = documented_operations();
    let excluded: Vec<Operation> = mounted
        .iter()
        .filter(|operation| is_outside_contract(operation))
        .cloned()
        .collect();

    assert!(
        !excluded.is_empty(),
        "no mounted route is excluded from the contract — if the probes and the \
         file server are now documented, remove the exclusions instead"
    );
    for operation in excluded {
        assert!(
            !documented.contains(&operation),
            "{} {} is excluded from the contract but documented in the public \
             spec; remove it from `is_outside_contract`",
            operation.0,
            operation.1
        );
    }
}

/// The Rocket-to-`OpenAPI` path translation is owned by this crate
/// (`crate::spec_path`), and the mounted-route comparison above runs on the
/// same function: a second copy would be free to drift, and a route that
/// stopped matching its own documentation would go unnoticed. These cases pin
/// the whole mapping — segment declarations, dots, the query part
/// and malformed input.
#[test]
fn rocket_paths_normalize_to_spec_templates() {
    // Named segments become placeholders.
    assert_eq!(
        to_spec_path("/get/metadata/<asset_id>"),
        "/get/metadata/{asset_id}"
    );
    // A zero-or-more segment drops the dots.
    assert_eq!(
        to_spec_path("/object/compressed/<file_path..>"),
        "/object/compressed/{file_path}"
    );
    assert_eq!(
        to_spec_path("/albums/view/<path..>/photos/<index>/raw"),
        "/albums/view/{path}/photos/{index}/raw"
    );
    // Query parameters are documented per parameter, not in the path.
    assert_eq!(to_spec_path("/get/prefetch?<locate>"), "/get/prefetch");
    assert_eq!(
        to_spec_path("/upload?<auto_rename>&<on_conflict>"),
        "/upload"
    );
    // A path without parameters is unchanged.
    assert_eq!(to_spec_path("/upload"), "/upload");
    assert_eq!(to_spec_path("/login"), "/login");
    assert_eq!(to_spec_path(""), "");
    // Not a segment declaration: the remainder is passed through rather than
    // silently dropped, so a malformed URI is visible in the comparison.
    assert_eq!(to_spec_path("/get/<broken"), "/get/<broken");
}

// ── Negative self-checks ──────────────────────────────────────────────────────
//
// The gates above only fail if the comparison still works. A refactor that
// emptied `undocumented_routes`, or a path-normalization change that silently
// made every route "match", would turn the contract gate into a no-op that
// still reports success. These tests feed the comparison deliberately drifted
// inputs and require it to notice, so the gate cannot be neutered silently.

/// Build an operation set from `(method, path)` pairs.
fn operations(entries: &[(Method, &str)]) -> HashSet<Operation> {
    entries
        .iter()
        .map(|(method, path)| (*method, (*path).to_string()))
        .collect()
}

#[test]
fn self_check_detects_an_undocumented_mounted_route() {
    let mounted = operations(&[
        (Method::Get, "/get/get-data"),
        (Method::Post, "/post/undeclared"),
    ]);
    let documented = operations(&[(Method::Get, "/get/get-data")]);

    let undetected = undocumented_routes(&mounted, &documented);
    assert!(
        undetected.contains("POST /post/undeclared"),
        "a mounted route missing from the spec must be reported, got: {undetected:?}"
    );
}

#[test]
fn self_check_detects_a_documented_operation_that_is_not_mounted() {
    // What a stale `path = "..."` in an annotation looks like: documented,
    // mounted under a different path.
    let mounted = operations(&[(Method::Post, "/post/index/album")]);
    let documented = operations(&[(Method::Post, "/post/index/album-RENAMED")]);

    let undetected = stale_operations(&documented, &mounted);
    assert!(
        undetected.contains("POST /post/index/album-RENAMED"),
        "a spec operation with no matching route must be reported, got: {undetected:?}"
    );
}

#[test]
fn self_check_reports_nothing_when_both_views_agree() {
    let entries = [
        (Method::Get, "/get/get-data"),
        (Method::Post, "/post/renew-hash-token"),
        (Method::Put, "/put/assign_album"),
    ];
    let mounted = operations(&entries);
    let documented = operations(&entries);

    assert_eq!(undocumented_routes(&mounted, &documented), "");
    assert_eq!(stale_operations(&documented, &mounted), "");
}

#[test]
fn self_check_does_not_report_excluded_routes_as_undocumented() {
    // If the exclusions were removed from the comparison, the probes and the
    // file server would be reported as drift on every run. This asserts the
    // filter is doing the work, and that the exclusions are still narrow.
    let mounted = operations(&[
        (Method::Get, "/get/test/record/{asset_id}"),
        (Method::Get, "/assets/{path}"),
        (Method::Post, "/post/real-route"),
    ]);
    let documented = operations(&[(Method::Post, "/post/real-route")]);

    let undetected = undocumented_routes(&mounted, &documented);
    assert_eq!(
        undetected, "",
        "test-only and file-server routes must stay out of the contract report"
    );
    // ...and an excluded prefix must not swallow a real route.
    let real_route = (Method::Get, "/get/test-but-real".to_string());
    assert!(!is_outside_contract(&real_route));
}

#[test]
fn self_check_detects_duplicate_operation_ids() {
    let spec = serde_json::json!({
        "paths": {
            "/get/get-data": {"get": {"operationId": "get_data"}},
            "/get/get-rows": {"get": {"operationId": "get_data"}},
            "/get/get-tags": {"get": {"operationId": "get_tags"}}
        }
    });

    let duplicates = duplicate_operation_ids(&spec);
    assert_eq!(
        duplicates,
        vec!["get_data: /get/get-data and /get/get-rows"]
    );

    let unique = duplicate_operation_ids(&serde_json::json!({
        "paths": {"/get/get-data": {"get": {"operationId": "get_data"}}}
    }));
    assert!(
        unique.is_empty(),
        "single-operation spec has no duplicates: {unique:?}"
    );
}

#[test]
fn self_check_detects_a_method_mismatch() {
    // Same path, different verb: `GET /get/config` documented while only
    // `POST /get/config` is mounted. Path-only comparison would miss it.
    let mounted = operations(&[(Method::Post, "/get/config")]);
    let documented = operations(&[(Method::Get, "/get/config")]);

    assert!(undocumented_routes(&mounted, &documented).contains("POST /get/config"));
    assert!(stale_operations(&documented, &mounted).contains("GET /get/config"));
}

// ── Shared 401 response component ─────────────────────────────────────────────
//
// Every operation that can answer 401 must reference the single
// `Unauthorized` component registered by `backend/src/openapi.rs`, so the
// meaning of a 401 is documented once instead of drifting per route.
//
// Which operations *can* answer 401 is decided elsewhere and not re-derived
// here: `openapi-sanity`'s P2 reads the guards in each handler signature and
// requires their outcome statuses to be declared. What the document must
// satisfy is checked below: the component is registered, and every 401 is a
// `$ref` to it rather than an inlined literal.

/// Parse the public spec.
fn public_spec() -> serde_json::Value {
    serde_json::from_str(&public_json()).expect("public spec must be valid JSON")
}

/// `GET /unauthorized` is a bodiless 401 probe, not an API authentication
/// failure, so it keeps an inline response instead of the shared component.
/// Named explicitly rather than exempted by tag, so a new page operation
/// cannot bypass the rule.
fn is_unauthorized_probe(method: &str, path: &str) -> bool {
    method == "get" && path == "/unauthorized"
}

/// The `401` response entry of an operation, or `Null` when it declares none.
fn unauthorized_response(operation: &serde_json::Value) -> &serde_json::Value {
    &operation["responses"]["401"]
}

#[test]
fn spec_registers_the_shared_unauthorized_response() {
    let spec = public_spec();
    let unauthorized = spec["components"]["responses"]["Unauthorized"]
        .as_object()
        .expect(
            "components.responses.Unauthorized is not registered — \
             `backend/src/openapi.rs` must declare `components(responses(Unauthorized))` \
             and import `crate::openapi_components::Unauthorized`",
        );
    let description = unauthorized
        .get("description")
        .and_then(|d| d.as_str())
        .unwrap_or_default();
    assert!(
        !description.is_empty(),
        "the Unauthorized component must describe when a 401 occurs"
    );
    assert!(
        spec["paths"]["/get/get-data"]["get"]["responses"]["401"]["$ref"]
            == "#/components/responses/Unauthorized",
        "the `$ref` target must match the registered component name"
    );
}

/// The shared 401 documents the JSON error body the 401 catcher answers
/// with, pinned to the catcher's own serialization so the documented
/// contract cannot rot beside it.
#[test]
fn unauthorized_component_documents_the_json_error_body() {
    let spec = public_spec();
    let body = &spec["components"]["responses"]["Unauthorized"]["content"]["application/json"];
    assert_eq!(
        body["schema"],
        serde_json::json!({"$ref": "#/components/schemas/UnauthorizedBody"}),
        "the 401 body must reference the documented error schema"
    );
    let answered = serde_json::to_value(AppError::new(ErrorKind::Auth, "Unauthorized"))
        .expect("the 401 catcher body must serialize");
    assert_eq!(
        &body["example"], &answered,
        "the documented 401 example must equal the 401 catcher's `AppError` serialization"
    );
}

#[test]
fn unauthorized_response_is_referenced_not_inlined() {
    let spec = public_spec();
    let paths = spec["paths"].as_object().expect("spec paths object");
    let mut violations = Vec::new();

    for (path, item) in paths {
        for (method, operation) in item.as_object().expect("path item object") {
            let unauthorized = unauthorized_response(operation);
            if unauthorized.is_null() {
                continue;
            }
            if is_unauthorized_probe(method, path) {
                continue;
            }
            let expected = serde_json::json!({
                "$ref": "#/components/responses/Unauthorized"
            });
            if unauthorized != &expected {
                violations.push(format!(
                    "{method} {path}: 401 must be `{expected}`, got `{unauthorized}`"
                ));
            }
        }
    }

    assert!(
        violations.is_empty(),
        "operations must reference the shared Unauthorized component instead of \
         inlining a duplicate response literal:\n{}",
        violations.join("\n")
    );
}

// ── Document ↔ source facts ───────────────────────────────────────────────────
//
// The document is generated from the annotations, and generation copies facts
// across without comparing them: the handler behind an operation, the
// optionality behind a parameter's `required`, the status behind a redirect,
// the vocabulary behind the global tags. `openapi-sanity` checks the
// annotations; the tests below check the document's copies against the source.

/// The annotated handler behind a public operation: `(handler, operation)`.
type Sourced<'a> = (&'a HandlerSummary, &'a serde_json::Value);

/// The shipped router tree, scanned once for the tests below.
///
/// The scan reads source files only, so — unlike `public_json` — it needs no
/// [`lock_state`], and a `OnceLock` keeps the parse cost at one run.
fn annotated_tree() -> &'static TreeReport {
    static REPORT: OnceLock<TreeReport> = OnceLock::new();
    REPORT.get_or_init(|| {
        let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
        scan_source_root(&manifest.join("src/router"), &manifest.join("src/error.rs"))
            .unwrap_or_else(|error| {
                panic!(
                    "the shipped router tree must scan: {}: {}",
                    error.file, error.message
                )
            })
    })
}

/// Every public operation paired with the annotated handler behind it.
///
/// `#[utoipauto]` collects the annotations under `src/router` and
/// `openapi_public` drops what it excludes, so each remaining operation comes
/// from exactly one handler: a lookup that finds none or several is a broken
/// pairing, and the tests below must not skip over it.
fn source_pairs(spec: &serde_json::Value) -> Vec<Sourced<'_>> {
    let mut pairs = Vec::new();
    for (path, item) in spec["paths"].as_object().expect("spec paths object") {
        for (method, operation) in item.as_object().expect("path item object") {
            let matches: Vec<&HandlerSummary> = annotated_tree()
                .handlers
                .iter()
                .filter(|handler| {
                    handler.verb.as_deref() == Some(method.as_str())
                        && handler
                            .path
                            .as_ref()
                            .is_some_and(|route_path| to_spec_path(route_path) == *path)
                })
                .collect();
            let [handler] = matches.as_slice() else {
                panic!(
                    "{method} {path}: expected one annotated handler, found {}: {}",
                    matches.len(),
                    matches
                        .iter()
                        .map(|handler| handler.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                );
            };
            pairs.push((*handler, operation));
        }
    }
    pairs
}

/// utoipa derives `operationId` from the handler it generates the operation
/// from, and generated clients name their methods after it. Nothing else in the
/// pipeline re-checks the derivation, so a rename that missed one side would
/// silently rename one client method.
#[test]
fn every_operation_id_is_the_handler_name() {
    let spec = public_spec();
    for (handler, operation) in source_pairs(&spec) {
        assert_eq!(
            operation["operationId"].as_str(),
            Some(handler.name.as_str()),
            "operationId must be the handler name for {} {}",
            handler.verb.as_deref().unwrap_or("?"),
            handler.path.as_deref().unwrap_or("?"),
        );
    }
}

/// A parameter's `required` is what clients validate against, and utoipa derives
/// it from the handler argument the `rocket_extras` feature reads — the route
/// wins, exactly as it does at runtime. The source gate checks declared
/// parameters against the signature; this checks what the document published,
/// derived parameters included.
#[test]
fn published_parameters_agree_with_the_signature() {
    let spec = public_spec();
    for (handler, operation) in source_pairs(&spec) {
        let parameters = operation["parameters"]
            .as_array()
            .map_or_default(Vec::as_slice);
        for parameter in parameters {
            let name = parameter["name"]
                .as_str()
                .expect("every parameter is named");
            let required = parameter["required"].as_bool().unwrap_or(false);
            let optional = handler
                .arguments
                .iter()
                .find(|(argument, _)| argument.as_str() == name)
                .map_or_else(
                    || {
                        panic!(
                            "{name}: published by the document but bound by no \
                         argument of {}",
                            handler.name
                        )
                    },
                    |(_, optional)| *optional,
                );
            assert_eq!(
                required,
                !optional,
                "{}: parameter {name} is published with required={required}, but the \
                 signature marks the argument {}",
                handler.name,
                if optional { "optional" } else { "required" },
            );
        }
    }
}

/// `redirect_to_login` answers `303 See Other`, a status that comes from the
/// handler's return type and never from the annotation alone. The chain from
/// signature to annotation is gated in `openapi-sanity` (P1); this holds its
/// end — what the document publishes.
#[test]
fn the_redirect_operation_publishes_see_other() {
    let spec = public_spec();
    let (_, operation) = source_pairs(&spec)
        .into_iter()
        .find(|(handler, _)| handler.name == "redirect_to_login")
        .expect("redirect_to_login must be published");
    assert!(
        !operation["responses"]["303"].is_null(),
        "redirect_to_login answers 303 See Other and the document must publish it; \
         the document declares responses {}",
        operation["responses"]
    );
}

/// The global tags are the document's sections; `tags.json` is the vocabulary
/// A3 holds annotations to. Two lists meant to be one — an operation carrying a
/// tag the document has no section for, or a section no annotation can reach —
/// fail here, where both are in the same room.
#[test]
fn the_document_sections_are_the_vocabulary() {
    let spec = public_spec();
    let sections: Vec<(String, String)> = spec["tags"]
        .as_array()
        .expect("the document declares global tags")
        .iter()
        .map(|tag| {
            (
                tag["name"]
                    .as_str()
                    .expect("every global tag is named")
                    .to_owned(),
                tag["description"]
                    .as_str()
                    .expect("every global tag describes its section")
                    .to_owned(),
            )
        })
        .collect();
    let declared: Vec<(String, String)> = vocabulary()
        .iter()
        .map(|entry| (entry.name.clone(), entry.description.clone()))
        .collect();
    assert_eq!(
        sections, declared,
        "the document's global tags must be tags.json, in the same order"
    );
}

// ── Prefetch filter body ──────────────────────────────────────────────────────
//
// `request_body = serde_json::Value` publishes an empty schema, so the prose
// description is the only place a generated client can learn what body the
// route accepts. The grammar is deliberately not published as a schema (that
// would commit the enum's variant names to the public API), so the description
// is the contract and must stay complete when the enum changes.

/// The published description must name the grammar type and show the wire key
/// of every `Expression` variant (`backend/src/model/expression.rs`). The enum
/// is externally tagged, so a client sends `{"Variant": value}`; checking the
/// whole key makes `Ext` fail unless `{"Ext":` is documented, not just
/// `{"ExtType":`.
#[test]
fn prefetch_description_names_every_filter_expression_variant() {
    let spec = public_spec();
    let description = spec["paths"]["/get/prefetch"]["post"]["description"]
        .as_str()
        .expect("POST /get/prefetch must publish a description");

    assert!(
        description.contains("`Expression`"),
        "POST /get/prefetch description must name the `Expression` grammar; \
         got:\n{description}"
    );
    for variant in [
        "Or",
        "And",
        "Not",
        "Tag",
        "ExtType",
        "Ext",
        "Model",
        "Make",
        "Path",
        "Album",
        "RootAlbum",
        "ParentAlbum",
        "Trashed",
        "Any",
    ] {
        let wire_key = format!("{{\"{variant}\":");
        assert!(
            description.contains(&wire_key),
            "POST /get/prefetch description must show the {variant} filter key; \
             got:\n{description}"
        );
    }
}

/// Prose only: the body stays an untyped `Value` rather than a `$ref` to a
/// published `Expression` schema. Pinning the empty schema keeps that public
/// API decision from being undone by accident.
#[test]
fn prefetch_filter_body_keeps_the_empty_schema() {
    let spec = public_spec();
    let schema = &spec["paths"]["/get/prefetch"]["post"]["requestBody"]["content"]["application/json"]
        ["schema"];
    assert_eq!(
        schema,
        &serde_json::json!({}),
        "the filter body must stay prose-only (request_body = Value); publishing \
         an Expression schema would fix its variant names in the public API"
    );
}
