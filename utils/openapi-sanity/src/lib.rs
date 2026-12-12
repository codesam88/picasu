//! Source-level checks on the `#[utoipa::path]` annotations.
//!
//! Twenty-seven rules are implemented
//! here: **section A**, the eight rules about the annotation's own shape;
//! **section B**, the five rules about what the annotation declares against what
//! the route already says; and **section P**, the four rules about response
//! statuses — what the handler can answer versus what `responses(…)` claims.
//! **Section S** keeps `x-picasu-auth` metadata honest. S1 pairs the extension
//! with its `security(…)` declaration; S2 compares the declared scheme groups
//! against the guards in the handler signature; S3 (dylint) compares the
//! credentials against the decoded claims type; S5 and S6 pin the read-only and
//! reauthentication behaviour; S7 enforces the public/explicit boundary; S8
//! compares the declared guard array with the signature — the only rule that
//! reads that field, which every other rule leaves untouched; S9 ties the role
//! constraint to the guards; S10 ties the effect class to the guards; S11 keeps
//! waivers honest; S12 closes the extension's field set and validates the
//! non-guard admission paths declared in `fallback`. What remains open is
//! listed under "Known gaps" in this crate's README.
//!
//! # What this crate holds, and what it must not
//!
//! This tool records **annotation conventions**, and it holds no facts about the
//! backend. Every constant here is a convention someone decided — a tag
//! vocabulary, a set of spellings utoipa also accepts — and every rule reads
//! something written in the `#[utoipa::path]` annotation or in the handler beside
//! it.
//!
//! That boundary is a design decision, not an accident, and the sign it is
//! crossed is recognisable: **if a rule seems to need a route path, a URL prefix,
//! a config value, a feature name, a mount table or a constant from the backend,
//! the rule belongs in the backend or in a just recipe, not here.** A copy of
//! such a fact in this crate is a second place to forget, and the gate built on
//! it is a gate that reports a stale copy rather than the truth. It happened once:
//! A3 briefly carried the backend's contract-exclusion prefixes so the test-only
//! probes could be exempt, and the honest resolution was a vocabulary entry
//! (`internal`) rather than a copy of a path list. The one convention this crate
//! does not read out of source is stated in `tags.json`, whose two mirrors — the
//! guide's table and the spec's global tags — are checked against the file by
//! tests.
//!
//! # Why the rules belong in the gate
//!
//! Why the parameter rules belong in the gate. `rocket_extras` reads the route
//! attribute, so the *route* wins: it supplies the path, the verb, and a derived
//! parameter and request body for every argument the handler binds. What an
//! annotation declares on top of that is merged in, and utoipa compares none of
//! it against what it just derived — so an annotation can advertise a parameter
//! no route reads, an optionality the route does not have, a body type the route
//! never parses, or a JSON media type for a form endpoint. Each of those is a
//! document that is wrong in a way no generated client can detect before the
//! call fails, and none of them shows up as anything in the document itself.
//!
//! Why the shape rules belong in the gate. Every one of them is invisible in the
//! generated document, because the document is generated *from* the annotation: a
//! restated path, a missing `responses(…)`, a tag outside the vocabulary, a
//! handler with no doc comment, a summary wrapped over two lines, a hand-set
//! `operation_id` and a hand-set `summary` or `description` each produce a
//! document that looks complete while carrying a wrong, missing or unsortable
//! field. The doc-comment rule is the sharpest case — before it existed, 49 of
//! the 61 published operations had no `summary` at all, and nothing in the
//! document showed that as a defect.
//!
//! # What the scan answers
//!
//! Every assertion reads something the tests decide what to make of, and all of
//! it comes from parsing the files with `syn` rather than comparing two derived
//! views:
//!
//! 1. which functions carry a `#[utoipa::path]` annotation,
//! 2. what the annotation declares ([`Annotation`]),
//! 3. what the handler's doc comment says ([`Located`] lines, and the paragraph
//!    utoipa turns into `summary`),
//! 4. what the route attribute binds ([`Route`]: its path segments, its query
//!    names and its `data = "…"` body argument),
//! 5. what each handler argument's type is ([`HandlerArgument`]), which is where
//!    an `Option`, a `Json<…>`, a `Data<…>` and a `Form<…>` are told apart.
//! 6. what success statuses a return type implies — fallibility through the
//!    tree's own `type X = Result<…>` aliases, `Redirect`, and the `Status::`
//!    constants a `Status` return writes in its body,
//! 7. which guards a signature names, and what their `FromRequest` impls
//!    anywhere in the scanned tree answer with (literal outcome statuses, or a
//!    dynamic mark when the status is computed),
//! 8. which `ErrorKind::` literals a body raises, and what the app-error map
//!    (`--app-error-map`) translates them to.
//!
//! # What section B does not cover, and why
//!
//! B1, B2 and B5 read a **declared parameter's** name, location, type and
//! description. utoipa
//! accepts two spellings for a parameter in `params(…)`, and only one is read:
//!
//! - The **inline tuple** — `("name" = Type, Query, description = "…")` — is
//!   read directly, and is the only form this repository uses.
//! - The **struct** — `params(SomeQueryStruct)`, or a struct mixed with tuples —
//!   hides the name, the location and the type behind a type the tool would have
//!   to resolve across files (find the `#[derive(IntoParams)]`, read its fields,
//!   apply its `#[param(…)]` overrides). No type in this repository derives
//!   `IntoParams`, so a resolver would ship untested against real code, and the
//!   entries are **counted rather than skipped**: [`Annotation::unread_params`]
//!   carries how many a scan could not read, `the_router_tree_is_clean` pins
//!   that count, and the first struct form to appear fails the pin rather than
//!   silently narrowing the rule.
//!
//! Two further limits are properties of utoipa's grammar rather than choices:
//!
//! - **A declared parameter has no `required` key.** utoipa 5.5's parameter
//!   feature list rejects it as an unknown attribute, and derives the documented
//!   `required` from the declared type alone (`!is_option`). So B2 compares the
//!   declared type's optionality with the handler argument's, which is what the
//!   document's `required` ends up saying either way.
//! - **A `Form<…>` binding has no schema type an annotation could name.** The
//!   payload carries `TempFile<'r>` and a lifetime, so B3 has nothing to compare
//!   and does not compare it. B4 covers what it *can* check — that the media type
//!   is `multipart/form-data` rather than utoipa's default.
//!
//! B1 also skips a declared parameter whose location is neither `Path` nor
//! `Query`: a header or cookie is not named anywhere in a Rocket route
//! attribute, so there is no route binding for it to disagree with.
//!
//! # What section A does not cover
//!
//! Four spellings utoipa accepts beside the ones section A reads are not shape
//! rules here; A9 fails closed on each instead, because an annotation carrying
//! one would otherwise reach no rule at all:
//!
//! - `method(GET)` is the parenthesised verb spelling; A1 rejects only the bare
//!   tokens in `RESTATED_VERBS`.
//! - `tags(["a", "b"])` sets tags in one list; A3 counts `tag = "…"` occurrences
//!   only.
//! - `context_path` sets a base path on the annotation; A1 rejects `path = "…"`.
//! - `security(…)` declares the operation's security requirements; S2
//!   interprets the scheme names against the guards in the signature, and S1
//!   pairs the declaration with `x-picasu-auth` metadata instead of leaving
//!   the two to drift.
//!
//! An unreadable `request_body = …` value is the declaration-side counterpart:
//! [`declared_body_matches_binding`] states it does not compare a schema it
//! cannot read, and A9 reports the declaration so it cannot sit in a clean
//! report as verified by nothing. `Option<T>` is readable: the wrapper only
//! decides `required`, and B3 compares the inner `T`.
//!
//! A3's vocabulary is [`TAGS_JSON`] (`tags.json`): one file states each tag's
//! name and description, the guide's "Tag conventions" table and the spec's
//! global tags mirror it, and a test holds each mirror to the file, so the three
//! change together.
//!
//! The residue shrank with the work: `trace` moved from unenforced to
//! `RESTATED_VERBS` once it was noticed that utoipa's `HttpMethod` accepts it as
//! a bare token.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use syn::spanned::Spanned;
use syn::{Attribute, Expr, FnArg, GenericArgument, ItemFn, Lit, Meta, Pat, PathArguments, Type};

/// One entry of the tag vocabulary: the name an annotation declares and the
/// description the published document and the guide's Subject column carry.
#[derive(serde::Deserialize)]
pub struct TagEntry {
    /// The tag as `tag = "…"` spells it.
    pub name: String,
    /// The subject the spec's global tags and the guide's table publish for it.
    pub description: String,
}

/// The tag vocabulary as the repository states it: `tags.json`, which A3 enforces.
///
/// This file is the single source. The "Tag conventions" table in
/// `docs/openapi-generator.md` and the spec's global `tags(...)` are its two
/// mirrors, each checked against it by a test, so neither can drift alone.
/// Neither mirror can be the source itself: the spec is generated from these
/// annotations, and the guide documents the spec — reading the vocabulary out of
/// either would check published output against its own input.
///
/// Adding a subject means changing this file and both mirrors in the same
/// change; the mirrors' tests say so.
///
/// `internal` is the one entry that names a group the generated reference never
/// renders: the operations outside the published API. Today those are the
/// test-only probes, which `openapi_public` strips from the committed artifact
/// along with the routes under the contract's exclusion prefixes, so a probe has
/// no section to be filed under. The entry says so in the vocabulary rather than
/// leaving those operations untagged, because a rule with an exemption is a rule
/// with a way round it, and a tag in a list is a fact a reader of the source can
/// see. Nothing in this crate decides *which* routes are internal — the backend
/// owns that — so the entry carries a name, not a rule about paths.
pub const TAGS_JSON: &str = include_str!("../tags.json");

/// The parsed [`TAGS_JSON`], for A3 and for the tests that hold the mirrors to it.
///
/// # Panics
///
/// Panics on first use if `tags.json` is not the array of `name`/`description`
/// objects it is documented to be: a malformed vocabulary file must fail every
/// consumer loudly rather than quietly accept no tags at all.
pub fn vocabulary() -> &'static [TagEntry] {
    static PARSED: OnceLock<Vec<TagEntry>> = OnceLock::new();
    PARSED.get_or_init(|| {
        serde_json::from_str(TAGS_JSON)
            .expect("tags.json must be an array of name/description objects")
    })
}

/// Bare verb tokens a `#[utoipa::path]` argument must not name, which A1
/// rejects.
///
/// With `rocket_extras` enabled, utoipa reads the verb and the path from the
/// route attribute, so a verb written in the annotation is a second copy of a
/// fact the route already states. Nothing compares the two copies, so a
/// restatement can only rot.
///
/// `trace` is here because it is a Rocket verb and utoipa's `HttpMethod`
/// accepts it, not because a Rocket route ever uses it — the plan's original
/// list of eight omitted it by oversight, and adding a name nothing writes costs
/// nothing while leaving the gap open would let a restatement through.
const RESTATED_VERBS: [&str; 9] = [
    "get", "post", "put", "delete", "head", "options", "patch", "trace", "route",
];

/// The Rocket verbs a route attribute can be written with, which is how a route
/// attribute is told from any other attribute on a handler.
///
/// A separate list from [`RESTATED_VERBS`] on purpose: that one is what utoipa's
/// `HttpMethod` accepts as a bare argument inside an annotation, and it holds
/// `trace` and `route`, which a Rocket route attribute is never written with.
/// This one is what `#[get]` / `#[post]` / … is.
const ROUTE_VERBS: [&str; 7] = ["get", "post", "put", "delete", "patch", "head", "options"];

/// Where a declared parameter is read from — utoipa's `ParameterIn`.
///
/// Only [`ParameterLocation::Path`] and [`ParameterLocation::Query`] are
/// checked, because only those two are named anywhere in a Rocket route
/// attribute. A header or cookie has no spelling in the route, so B1 has
/// nothing to compare it against.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParameterLocation {
    /// `<segment>` in the route's path.
    Path,
    /// `?<name>` in the route's query part.
    Query,
    /// `<header>` in the request.
    Header,
    /// `<cookie>` in the request.
    Cookie,
}

/// One parameter an annotation declares inline: `("name" = Type, Query, …)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredParameter {
    /// The declared name, which is the key the document publishes.
    pub name: String,
    /// Where the annotation says it is read from.
    pub location: ParameterLocation,
    /// The declared type as written (`Option<bool>`, `String`).
    pub declared_type: String,
    /// Whether the declared type is an `Option<…>`, which is — for lack of any
    /// `required` key in utoipa's grammar — exactly what makes the document call
    /// the parameter optional.
    pub declared_optional: bool,
    /// The `description = "…"` the tuple carries, if any.
    ///
    /// A bound parameter's description reaches the document only from here —
    /// `rocket_extras` supplies the name, the location and the schema, but it
    /// reads no annotation — which is what B5 checks.
    pub description: Option<String>,
    /// The line the parameter is written on.
    pub line: usize,
}

/// What a `request_body` declaration puts in the document's schema.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredBody {
    /// `request_body = T` or `request_body = Option<T>` — the named schema,
    /// which is what B3 compares with the route's binding. The `Option` is
    /// peeled: it decides the published `required`, not the schema.
    Type(String),
    /// A declaration whose schema this tool does not read: `inline(…)`, a
    /// `[T]` array, or the `request_body(content = …)` group form.
    Unreadable,
    /// A `request_body = …` value whose spelling this crate does not model —
    /// a parenthesised or bracketed expression (`inline(…)`, `[T]`). Unlike
    /// [`Self::Unreadable`], which the group form also reaches and which B4
    /// reads a media type from, this one is a finding of its own: A9 reports
    /// it rather than letting B3 skip a body it never compared.
    Unsupported(String),
}

impl DeclaredBody {
    /// The declared type as written, if the declaration names one.
    pub fn type_name(&self) -> Option<&str> {
        match self {
            Self::Type(name) => Some(name),
            Self::Unreadable | Self::Unsupported(_) => None,
        }
    }
}

/// One reported problem, rendered as `path:line: identity: what is wrong`.
///
/// The identity comes first inside the text so that a reader scanning the
/// rendered findings sees the handler before the explanation, and the path and
/// line stay machine-usable for a jump-to-source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// Path as written by the scan, relative to the source root.
    pub file: String,
    /// 1-based line the finding points at.
    pub line: usize,
    /// `identity: what is wrong`, both halves lowercase.
    pub text: String,
}

impl fmt::Display for Finding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}: {}", self.file, self.line, self.text)
    }
}

impl Finding {
    /// A finding anchored at a 1-based line of `file`.
    pub fn at(file: &str, line: usize, identity: &str, text: &str) -> Self {
        Self {
            file: file.to_owned(),
            line,
            text: format!("{identity}: {text}"),
        }
    }
}

/// Render findings for an assertion message or a console report, one per line,
/// sorted by location so a diff between two runs shows only what moved.
pub fn render(findings: &[Finding]) -> String {
    let mut sorted: Vec<&Finding> = findings.iter().collect();
    sorted.sort_by(|a, b| (&a.file, a.line).cmp(&(&b.file, b.line)));
    sorted
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join("\n")
}

/// A value read from the source together with the 1-based line it was written
/// on, so a finding can point at the token rather than at the handler.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Located<T> {
    /// The value as written.
    pub value: T,
    /// Where it is written, 1-based.
    pub line: usize,
}

impl<T> Located<T> {
    /// A value at a line.
    pub fn new(value: T, line: usize) -> Self {
        Self { value, line }
    }
}

/// A status code as `responses(…)` declares it, or the text of a spelling this
/// crate cannot read — `status = StatusCode::OK`, an entry with no status key.
///
/// An unreadable entry is a finding of its own (A9-style fail closed): the P4
/// universe comparison cannot vouch for a declared code it never saw, and
/// skipping it would let the rest of the comparison report a completeness it
/// does not have.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StatusValue {
    /// A numeric status code.
    Code(u16),
    /// The raw spelling of a status this crate did not understand.
    Unreadable(String),
}

/// What a `#[utoipa::path(…)]` annotation declares, read far enough for the
/// shape rules of section A and the declaration rules of sections B and P.
///
/// Only what a rule asserts on is kept. Parsed from the attribute's own token
/// stream rather than through `syn::Meta`, so a value this crate does not model —
/// an extension, a response schema — is skipped over instead of rejected: the
/// annotation grammar belongs to utoipa, and a rule that could not parse a legal
/// annotation would report a tree it never understood.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Annotation {
    /// `path = "…"`, with the line it is written on.
    pub path: Option<Located<String>>,
    /// The first bare verb token, with the line it is written on. One is enough:
    /// the finding names the spelling, and a second one is the same defect.
    pub verb: Option<Located<String>>,
    /// `operation_id = …`, with the line it is written on.
    pub operation_id: Option<Located<String>>,
    /// `summary = "…"`, with the line it is written on. A7 rejects it: utoipa
    /// derives the field from the doc comment otherwise.
    pub summary: Option<Located<String>>,
    /// `description = "…"`, with the line it is written on. A7 rejects it for the
    /// same reason as [`Annotation::summary`].
    pub description: Option<Located<String>>,
    /// Every `tag = "…"`, with the line each is written on.
    pub tags: Vec<Located<String>>,
    /// How many entries `responses(…)` declares, or `None` when the annotation
    /// declares no `responses(…)` at all — a different defect from an empty one.
    pub responses: Option<Located<usize>>,
    /// Every status `responses(…)` declares, with the line each is written on.
    /// Section P compares these against what the handler can answer.
    pub statuses: Vec<Located<StatusValue>>,
    /// Every parameter `params(…)` declares in the inline tuple form. The struct
    /// form is not read; see [`Annotation::unread_params`].
    pub params: Vec<DeclaredParameter>,
    /// How many `params(…)` entries are in a form the rules cannot read. Counted
    /// rather than skipped, so that the first one to appear fails a coverage pin
    /// instead of quietly narrowing B1, B2 and B5.
    pub unread_params: usize,
    /// Top-level arguments the parser did not model, with the line each is
    /// written on: `method(…)`, `tags([…])`, `context_path = …` and every other
    /// argument outside the modeled grammar.
    ///
    /// Recorded rather than dropped so A9 can fail closed on them — an argument
    /// this crate does not read reaches no rule, and a clean report would claim
    /// a check that never ran. Bare tokens are not recorded: utoipa rejects an
    /// identifier outside its own list at compile time, so a compiling
    /// annotation cannot carry one.
    pub unsupported: Vec<Located<String>>,
    /// `request_body`, with the line it is written on, or `None` when the
    /// annotation declares none.
    pub request_body: Option<Located<DeclaredBody>>,
    /// Whether the annotation declares `security(...)`, with the line it is
    /// written on. S1 pairs the declaration with `x-picasu-auth` metadata;
    /// S2 compares its scheme names against the signature guards.
    pub has_security: Option<Located<()>>,
    /// The scheme-name groups declared by `security(...)`, with the line it is
    /// written on. `None` when the annotation declares no `security(...)`. Each
    /// group is the set of schemes that must all hold for that alternative.
    pub security_groups: Option<Located<Vec<BTreeSet<String>>>>,
    /// `x-picasu-*` extension keys the annotation declares, with the line each
    /// is written on. A modeled extension reaches section S; any other
    /// extension key stays in `unsupported` so A9 keeps failing closed on it.
    pub auth_extensions: Vec<Located<String>>,
    /// The `guards` array inside `x-picasu-auth`, with the extension's line.
    /// `None` when the extension declares no readable array; S8 fails closed on
    /// that, because nothing else compares the array with the signature.
    pub guard_names: Option<Located<Vec<String>>>,
    /// The `admin` role constraint inside `x-picasu-auth`, with its line.
    pub admin_role: Option<Located<String>>,
    /// The `effects` array inside `x-picasu-auth`, with the extension's line.
    pub effects: Option<Located<Vec<String>>>,
    /// The `invariants` array inside `x-picasu-auth`, with the extension's
    /// line.
    pub invariants: Option<Located<Vec<String>>>,
    /// The `waivers` object inside `x-picasu-auth`: rule id → reason. A waiver
    /// exempts the operation from one rule, and carries the reason it does.
    pub waivers: Option<Located<Vec<(String, String)>>>,
    /// The `fallback` array inside `x-picasu-auth`: non-guard admission paths
    /// the handler falls back to when its guards do not admit the caller.
    pub fallback: Option<Located<Vec<String>>>,
    /// The top-level keys `x-picasu-auth` declares, with the extension's line.
    /// S12 rejects a key no rule reads, so a renamed or retired field cannot
    /// linger as dead data in the annotation.
    pub auth_fields: Option<Located<Vec<String>>>,
    /// The media type the `request_body` names explicitly, either
    /// `request_body(content_type = "…")` or a `request_body(content(… = …))`
    /// group. `None` means the annotation names none and utoipa guesses one.
    pub body_content_type: Option<Located<String>>,
}

impl Annotation {
    /// Read an annotation's arguments.
    ///
    /// An annotation written as a bare `#[utoipa::path]` has no arguments at all
    /// and yields the default: every rule that requires something to be declared
    /// then reports it, which is the honest reading of an empty annotation.
    pub fn parse(attribute: &Attribute) -> Self {
        let Meta::List(list) = &attribute.meta else {
            return Self::default();
        };
        let mut annotation = Self::default();
        let mut cursor = list.tokens.clone().into_iter();
        let tokens = &mut cursor;

        while let Some(tree) = tokens.next() {
            let TokenTree::Ident(ident) = &tree else {
                // A stray comma or a value this loop already consumed.
                continue;
            };
            let name = ident.to_string();
            let line = ident.span().start().line;

            match tokens.next() {
                // `name = value`
                Some(TokenTree::Punct(punct)) if punct.as_char() == '=' => {
                    // The value runs to the next top-level comma, which is more
                    // than one token for a path (`serde_json::Value`) or a
                    // generic argument list.
                    let mut rest = tokens.clone();
                    let mut value = String::new();
                    let mut value_is_group = false;
                    for tree in rest.by_ref() {
                        match &tree {
                            TokenTree::Punct(punct) if punct.as_char() == ',' => break,
                            TokenTree::Group(group) => {
                                value_is_group = matches!(
                                    group.delimiter(),
                                    Delimiter::Parenthesis | Delimiter::Bracket
                                );
                                value.push_str(&group.to_string());
                            }
                            tree => match tree {
                                // A string literal is read as its text, not as
                                // its source spelling, so a tag is `albums`
                                // rather than `"albums"`.
                                TokenTree::Literal(literal) => {
                                    value.push_str(&literal_text(literal))
                                }
                                tree => value.push_str(&tree.to_string()),
                            },
                        }
                    }
                    *tokens = rest;
                    // Read at the top level only. `description` is also the key of
                    // a response entry, and those live inside the `responses(…)`
                    // group, which the arm below never looks into — so A7 cannot
                    // mistake a documented status code for a hand-set description.
                    match name.as_str() {
                        "path" => {
                            annotation
                                .path
                                .get_or_insert_with(|| Located::new(value, line));
                        }
                        "operation_id" => {
                            annotation
                                .operation_id
                                .get_or_insert_with(|| Located::new(value, line));
                        }
                        "summary" => {
                            annotation
                                .summary
                                .get_or_insert_with(|| Located::new(value, line));
                        }
                        "description" => {
                            annotation
                                .description
                                .get_or_insert_with(|| Located::new(value, line));
                        }
                        "tag" => annotation.tags.push(Located::new(value, line)),
                        // `request_body = T` names a schema. `Option<T>` names
                        // the same schema with `required: false`, so B3 peels
                        // the wrapper and compares `T`. `inline(…)`, `[T]` and
                        // other group spellings stay unsupported: A9 reports
                        // them instead of leaving B3 to skip a body it never
                        // compared.
                        "request_body" => {
                            let body = if value_is_group {
                                DeclaredBody::Unsupported(value)
                            } else if let Some(inner) = optional_body_type(&value) {
                                DeclaredBody::Type(inner)
                            } else {
                                // A type path is written `serde_json :: Value`;
                                // the spaces are the token stream's, not the
                                // reader's.
                                DeclaredBody::Type(value.replace(' ', ""))
                            };
                            annotation
                                .request_body
                                .get_or_insert_with(|| Located::new(body, line));
                        }
                        // Anything else is a top-level argument utoipa may
                        // accept that this crate does not read; recorded for A9.
                        _ => annotation.unsupported.push(Located::new(name, line)),
                    }
                }
                // `name(…)`
                Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => {
                    match name.as_str() {
                        "responses" => {
                            annotation.responses =
                                Some(Located::new(entries_in(&group.stream()), line));
                            read_response_statuses(&group.stream(), &mut annotation);
                        }
                        "params" => read_params(&group.stream(), &mut annotation),
                        "request_body" => {
                            read_request_body_group(&group.stream(), line, &mut annotation)
                        }
                        // `security(…)` declares the operation's security
                        // requirements. The scheme names are not interpreted
                        // by this checker, but the declaration is recorded so
                        // section S can pair it with `x-picasu-auth` metadata.
                        "security" => {
                            read_security(&group.stream(), line, &mut annotation);
                        }
                        // `extensions(…)` carries per-entry `("key" = value)`
                        // pairs. Keys under the project's `x-picasu-*`
                        // vocabulary are modeled for section S; any other key
                        // is recorded for A9 instead of dropped.
                        "extensions" => read_extensions(&group.stream(), line, &mut annotation),
                        // `method(GET)`, `tags([…])` and the rest: legal utoipa
                        // spellings outside the modeled grammar, recorded for
                        // A9 rather than dropped.
                        _ => annotation.unsupported.push(Located::new(name, line)),
                    }
                }
                // `name` — a bare token, which for a verb is the restatement A1
                // rejects and for anything else is a list A has no rule about.
                _ => {
                    if RESTATED_VERBS.contains(&name.as_str()) {
                        annotation
                            .verb
                            .get_or_insert_with(|| Located::new(name, line));
                    }
                }
            }
        }

        annotation
    }
}

/// The text of a string literal token, without its quotes.
fn literal_text(literal: &proc_macro2::Literal) -> String {
    literal.to_string().trim_matches('"').to_owned()
}

/// Read `params(…)`: every inline `("name" = Type, Location, …)` entry becomes a
/// [`DeclaredParameter`], and every entry in any other form is counted as
/// unread.
///
/// The two forms are told apart the way utoipa tells them apart — an entry that
/// is parenthesised is a tuple, anything else is a type to resolve — which is why
/// a struct form is counted rather than guessed at. See [`Annotation::unread_params`]
/// for why that count is a coverage pin and not a silent skip.
fn read_params(stream: &TokenStream, annotation: &mut Annotation) {
    for entry in split_entries(stream) {
        let mut trees = entry.into_iter();
        let Some(TokenTree::Group(tuple)) = trees.next() else {
            annotation.unread_params += 1;
            continue;
        };
        let line = tuple.span().start().line;

        // `"name" = Type` is the first entry; the location is the next one, and
        // whatever follows that is a feature (`description`, `example`, …).
        let fields = split_entries(&tuple.stream());
        let mut head = fields
            .first()
            .map_or_else(TokenStream::new, Clone::clone)
            .into_iter();
        let Some(TokenTree::Literal(name)) = head.next() else {
            annotation.unread_params += 1;
            continue;
        };
        let declared = head
            .filter(|tree| !matches!(tree, TokenTree::Punct(punct) if punct.as_char() == '='))
            .map(|tree| tree.to_string())
            .collect::<Vec<_>>()
            .join("")
            .replace(' ', "");
        let location = fields
            .get(1)
            .map(|field| field.to_string())
            .and_then(|field| {
                parameter_location(field.split_whitespace().next().unwrap_or_default())
            });
        let Some(location) = location else {
            annotation.unread_params += 1;
            continue;
        };
        // Whatever follows the location is a feature (`description = "…"`,
        // `example = …`, …); B5 reads the first `description` key among them.
        let description = fields.iter().skip(2).find_map(|field| {
            let trees = field.clone().into_iter().collect::<Vec<_>>();
            let index = trees.iter().position(
                |tree| matches!(tree, TokenTree::Ident(ident) if ident == "description"),
            )?;
            match (trees.get(index + 1), trees.get(index + 2)) {
                (Some(TokenTree::Punct(eq)), Some(TokenTree::Literal(value)))
                    if eq.as_char() == '=' =>
                {
                    Some(literal_text(value))
                }
                _ => None,
            }
        });
        annotation.params.push(DeclaredParameter {
            name: literal_text(&name),
            location,
            declared_optional: type_is_optional(&declared),
            declared_type: declared,
            description,
            line,
        });
    }
}

/// utoipa's `ParameterIn` as the token it is written with. `None` for anything
/// else, which puts the entry outside what B1, B2 and B5 can read.
fn parameter_location(token: &str) -> Option<ParameterLocation> {
    match token {
        "Path" => Some(ParameterLocation::Path),
        "Query" => Some(ParameterLocation::Query),
        "Header" => Some(ParameterLocation::Header),
        "Cookie" => Some(ParameterLocation::Cookie),
        _ => None,
    }
}

/// Read `request_body(…)`: the media type it names explicitly, and a body whose
/// schema is a `content = …` value this crate does not read.
///
/// `content_type = "…"` names the media type on its own; the group form,
/// `content("mime" = Schema)`, names it as the key of each media-type entry. Both
/// spellings are read, because both say the same thing and utoipa rejects the
/// combination of the two.
fn read_request_body_group(stream: &TokenStream, line: usize, annotation: &mut Annotation) {
    annotation
        .request_body
        .get_or_insert_with(|| Located::new(DeclaredBody::Unreadable, line));

    for entry in split_entries(stream) {
        let mut trees = entry.into_iter();
        let Some(TokenTree::Ident(key)) = trees.next() else {
            continue;
        };
        let key_line = key.span().start().line;
        // `content_type = "mime"` names the media type on its own; the group form,
        // `content(Schema = "mime")`, names it inside the `content` argument.
        let media_type = match key.to_string().as_str() {
            "content_type" => trees.find_map(|tree| match tree {
                TokenTree::Literal(literal) => Some(literal_text(&literal)),
                _ => None,
            }),
            "content" => trees.find_map(|tree| match tree {
                TokenTree::Group(group) => first_literal(&group.stream()),
                _ => None,
            }),
            _ => None,
        };
        if let Some(media_type) = media_type {
            annotation
                .body_content_type
                .get_or_insert_with(|| Located::new(media_type, key_line));
        }
    }
}

/// Read `extensions(…)`: each entry is `("key" = value)`. Keys under the
/// project's `x-picasu-*` vocabulary are modeled for section S; any other key
/// is recorded as unsupported so A9 keeps failing closed on it. Values are not
/// read — the extension's shape is generated output's concern, while the
/// pairing rule only needs the declared key.
fn read_extensions(stream: &TokenStream, line: usize, annotation: &mut Annotation) {
    for entry in split_entries(stream) {
        let mut trees = entry.into_iter();
        let Some(TokenTree::Group(tuple)) = trees.next() else {
            continue;
        };
        if tuple.delimiter() != Delimiter::Parenthesis {
            continue;
        }
        let mut fields = tuple.stream().into_iter();
        let key = match fields.next() {
            Some(TokenTree::Literal(literal)) => literal_text(&literal),
            _ => continue,
        };
        if key.starts_with("x-picasu-") {
            if key == "x-picasu-auth" {
                annotation.guard_names = collect_string_array(&tuple.stream(), "guards")
                    .map(|names| Located::new(names, line));
                annotation.admin_role = collect_string_value(&tuple.stream(), "admin")
                    .map(|role| Located::new(role, line));
                annotation.effects = collect_string_array(&tuple.stream(), "effects")
                    .map(|values| Located::new(values, line));
                annotation.invariants = collect_string_array(&tuple.stream(), "invariants")
                    .map(|values| Located::new(values, line));
                annotation.waivers = collect_string_map(&tuple.stream(), "waivers")
                    .map(|entries| Located::new(entries, line));
                annotation.fallback = collect_string_array(&tuple.stream(), "fallback")
                    .map(|values| Located::new(values, line));
                annotation.auth_fields =
                    first_object_keys(&tuple.stream()).map(|fields| Located::new(fields, line));
            }
            annotation.auth_extensions.push(Located::new(key, line));
        } else {
            annotation.unsupported.push(Located::new(key, line));
        }
    }
}

/// The string entries of the `"guards": [...]` array inside the extension's
/// JSON value, or `None` when the value carries no readable array.
///
/// The extension value is `json!({…})`, so the array is a bracket group in the
/// token stream. Walking for it keeps this crate's parser dependency-free, at
/// the cost of matching the key textually — the same trade-off the annotation
/// reader makes everywhere else.
fn collect_string_array(stream: &TokenStream, key: &str) -> Option<Vec<String>> {
    let mut key_seen = false;
    for tree in stream.clone() {
        match tree {
            TokenTree::Literal(literal) if literal_text(&literal) == key => {
                key_seen = true;
            }
            TokenTree::Group(group) => {
                if key_seen && group.delimiter() == Delimiter::Bracket {
                    let names = split_entries(&group.stream())
                        .into_iter()
                        .filter_map(|entry| match entry.into_iter().next() {
                            Some(TokenTree::Literal(literal)) => Some(literal_text(&literal)),
                            _ => None,
                        })
                        .collect();
                    return Some(names);
                }
                if !key_seen && let Some(names) = collect_string_array(&group.stream(), key) {
                    return Some(names);
                }
                key_seen = false;
            }
            _ => {}
        }
    }
    None
}

/// The string value of `"<key>": "…"` inside the extension's JSON value.
fn collect_string_value(stream: &TokenStream, key: &str) -> Option<String> {
    let mut trees = stream.clone().into_iter().peekable();
    loop {
        let tree = trees.next()?;
        match tree {
            // A literal equal to the key is the *key* only when a separator
            // follows; otherwise it is some other field's value.
            TokenTree::Literal(literal)
                if literal_text(&literal) == key
                    && matches!(trees.peek(), Some(TokenTree::Punct(punct)) if punct.as_char() == ':' || punct.as_char() == '=') =>
            {
                trees.next();
                match trees.next() {
                    Some(TokenTree::Literal(value)) => return Some(literal_text(&value)),
                    _ => return None,
                }
            }
            TokenTree::Group(group) => {
                if let Some(value) = collect_string_value(&group.stream(), key) {
                    return Some(value);
                }
            }
            _ => {}
        }
    }
}

/// The `"<key>": { "<rule>": "<reason>" }` object inside the extension's JSON
/// value, as (rule, reason) pairs.
fn collect_string_map(stream: &TokenStream, key: &str) -> Option<Vec<(String, String)>> {
    let mut key_seen = false;
    for tree in stream.clone() {
        match tree {
            TokenTree::Literal(literal) if literal_text(&literal) == key => {
                key_seen = true;
            }
            TokenTree::Group(group) => {
                if key_seen && group.delimiter() == Delimiter::Brace {
                    let entries = split_entries(&group.stream())
                        .into_iter()
                        .filter_map(|entry| {
                            let mut fields = entry.into_iter();
                            let rule = match fields.next() {
                                Some(TokenTree::Literal(literal)) => literal_text(&literal),
                                _ => return None,
                            };
                            let reason = fields.find_map(|tree| match tree {
                                TokenTree::Literal(literal) => Some(literal_text(&literal)),
                                _ => None,
                            })?;
                            Some((rule, reason))
                        })
                        .collect();
                    return Some(entries);
                }
                if !key_seen && let Some(entries) = collect_string_map(&group.stream(), key) {
                    return Some(entries);
                }
                key_seen = false;
            }
            _ => {}
        }
    }
    None
}

/// Read `security(…)`: each top-level entry is one alternative requirement
/// group, and the scheme names inside it are the schemes that must all hold.
/// `security(())` yields one empty group; `security()` yields none.
fn read_security(stream: &TokenStream, line: usize, annotation: &mut Annotation) {
    let mut groups = Vec::new();
    for entry in split_entries(stream) {
        let mut trees = entry.into_iter();
        let group = match trees.next() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => group,
            _ => continue,
        };
        let mut schemes = BTreeSet::new();
        for inner in split_entries(&group.stream()) {
            let mut inner_trees = inner.into_iter();
            if let Some(TokenTree::Literal(literal)) = inner_trees.next() {
                schemes.insert(literal_text(&literal));
            }
        }
        groups.push(schemes);
    }
    annotation
        .security_groups
        .get_or_insert_with(|| Located::new(groups, line));
    annotation
        .has_security
        .get_or_insert_with(|| Located::new((), line));
}

/// The text of the first string literal anywhere in these tokens, descending into
/// groups.
///
/// utoipa's group form nests its media type inside a per-entry parenthesis —
/// `content((Object = "multipart/form-data"))` — so the depth is not fixed and
/// the only honest reading is the first literal at whatever depth it sits.
fn first_literal(stream: &TokenStream) -> Option<String> {
    stream.clone().into_iter().find_map(|tree| match tree {
        TokenTree::Literal(literal) => Some(literal_text(&literal)),
        TokenTree::Group(group) => first_literal(&group.stream()),
        _ => None,
    })
}

/// The top-level keys of the first `{…}` object inside the extension value.
///
/// The extension is `json!({…})`, so the object is a brace group nested in the
/// macro call. Reading the key set rather than the values keeps S12's field
/// vocabulary in one place: a key the other readers do not know stays visible
/// instead of becoming dead data.
fn first_object_keys(stream: &TokenStream) -> Option<Vec<String>> {
    for tree in stream.clone() {
        match tree {
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                return Some(
                    split_entries(&group.stream())
                        .into_iter()
                        .filter_map(|entry| first_literal(&entry))
                        .collect(),
                );
            }
            TokenTree::Group(group) => {
                if let Some(keys) = first_object_keys(&group.stream()) {
                    return Some(keys);
                }
            }
            _ => {}
        }
    }
    None
}

/// Split a group into its comma-separated entries, the way utoipa parses
/// `params(…)`, `responses(…)` and `extensions(…)`.
///
/// Angle brackets nest, so a comma inside a generic argument list — `("x" =
/// HashMap<String, u32>, Query)` — does not end the entry. Nothing else needs
/// tracking: every other delimiter reaches `syn` as a group, and a comma inside
/// one is already part of that group.
fn split_entries(stream: &TokenStream) -> Vec<TokenStream> {
    let mut entries = Vec::new();
    let mut current = TokenStream::new();
    let mut depth: usize = 0;
    for tree in stream.clone() {
        if let TokenTree::Punct(punct) = &tree {
            match punct.as_char() {
                '<' => depth += 1,
                '>' => depth = depth.saturating_sub(1),
                ',' if depth == 0 => {
                    if !current.is_empty() {
                        entries.push(std::mem::take(&mut current));
                    }
                    continue;
                }
                _ => {}
            }
        }
        current.extend(Some(tree));
    }
    if !current.is_empty() {
        entries.push(current);
    }
    entries
}

/// How many comma-separated entries a group holds, ignoring empty ones — the
/// shape utoipa parses `responses(…)`, `params(…)` and `extensions(…)` in.
fn entries_in(stream: &TokenStream) -> usize {
    let mut entries = 0;
    let mut open = false;
    for tree in stream.clone() {
        match tree {
            TokenTree::Punct(punct) if punct.as_char() == ',' => {
                if open {
                    entries += 1;
                }
                open = false;
            }
            _ => open = true,
        }
    }
    if open {
        entries += 1;
    }
    entries
}

/// Read every `responses(…)` entry's `status = …` into
/// [`Annotation::statuses`].
///
/// An entry whose status is not a plain integer literal — or that has no
/// `status` key at all — is recorded as [`StatusValue::Unreadable`] with its
/// text, so section P reports it instead of comparing a set it only partly
/// read.
fn read_response_statuses(stream: &TokenStream, annotation: &mut Annotation) {
    for entry in split_entries(stream) {
        let mut trees = entry.clone().into_iter();
        let tuple = match trees.next() {
            Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Parenthesis => group,
            other => {
                // An entry in a shape the parser does not model still declares
                // something; recording it as unreadable keeps P4 from claiming a
                // completeness it does not have.
                let line = other.as_ref().map_or(0, |tree| tree.span().start().line);
                annotation.statuses.push(Located::new(
                    StatusValue::Unreadable(entry.to_string()),
                    line,
                ));
                continue;
            }
        };
        let inner: Vec<TokenTree> = tuple.stream().into_iter().collect();
        let mut found_status = false;
        for index in 0..inner.len() {
            let TokenTree::Ident(key) = &inner[index] else {
                continue;
            };
            if key != "status" {
                continue;
            }
            let Some(TokenTree::Punct(assign)) = inner.get(index + 1) else {
                continue;
            };
            if assign.as_char() != '=' {
                continue;
            }
            found_status = true;
            let line = key.span().start().line;
            let value = match inner.get(index + 2) {
                Some(TokenTree::Literal(literal)) => {
                    let text = literal_text(literal);
                    match text.trim().parse::<u16>() {
                        Ok(code) => StatusValue::Code(code),
                        Err(_) => StatusValue::Unreadable(text),
                    }
                }
                Some(other) => StatusValue::Unreadable(other.to_string()),
                None => StatusValue::Unreadable(String::new()),
            };
            annotation.statuses.push(Located::new(value, line));
        }
        if !found_status {
            let line = tuple.span().start().line;
            let text = tuple.stream().to_string();
            annotation
                .statuses
                .push(Located::new(StatusValue::Unreadable(text), line));
        }
    }
}

/// The lines of a handler's doc comment, in source order.
///
/// `///` reaches `syn` as a `#[doc = "…"]` attribute, so this is the doc comment
/// without a second source format to read. The text is trimmed the way a reader
/// sees it, which is also what decides whether a line is a paragraph break.
fn doc_comment(handler: &ItemFn) -> Vec<Located<String>> {
    handler
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("doc"))
        .filter_map(|attribute| {
            let Meta::NameValue(name_value) = &attribute.meta else {
                return None;
            };
            let Expr::Lit(expression) = &name_value.value else {
                return None;
            };
            let Lit::Str(text) = &expression.lit else {
                return None;
            };
            Some(Located::new(
                text.value().trim().to_owned(),
                attribute.span().start().line,
            ))
        })
        .collect()
}

/// Is a type as written an `Option<…>`?
///
/// The test is on the last path segment rather than on a prefix, so both
/// `Option<T>` and `std::option::Option<T>` are optional, but a type merely named
/// `OptionalThing` is not.
fn type_is_optional(text: &str) -> bool {
    head_segment(text).rsplit("::").next() == Some("Option")
}

/// The schema an `Option<T>` request body declares: `T`.
///
/// utoipa derives `required: false` from the wrapper but publishes `T`'s
/// schema, so B3 has to compare `T` with the route's binding. Qualified
/// `std::option::Option<T>` is peeled like the bare spelling, as it is for
/// parameters. Only one layer is removed: `Option<Option<T>>` names
/// `Option<T>`, which is the schema utoipa is handed.
fn optional_body_type(value: &str) -> Option<String> {
    let compact = value.replace(' ', "");
    if !type_is_optional(&compact) {
        return None;
    }
    let (_, rest) = compact.split_once('<')?;
    let (inner, _) = rest.rsplit_once('>')?;
    (!inner.is_empty()).then(|| inner.to_owned())
}

/// The outermost type name of a type as written: `Json<CreateAlbum>` is `Json`,
/// `serde_json::Value` is `serde_json::Value`.
fn head_segment(text: &str) -> &str {
    text.split('<').next().unwrap_or(text).trim()
}

/// What a handler argument's type says the request body is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BodyBinding {
    /// `Json<T>` or `Data<T>`, optionally through an `Option` — a JSON body the
    /// route parses into `T`.
    Json(String),
    /// `Form<T>`, optionally through an `Option` or a `Result<Form<T>, Errors>` —
    /// a `multipart/form-data` body.
    Form(String),
    /// Not a body binding: a guard, a plain query argument, or a type these rules
    /// do not read.
    None,
}

/// Read the body a handler argument's type binds.
///
/// `Option<…>` and a `Result<…>` are peeled because both appear around a body
/// guard in Rocket — `Option<Json<T>>` for an optional body, and
/// `Result<Form<T>, Errors<'_>>` for a form Rocket may fail to parse — and the
/// guard underneath is what says what the body is.
pub fn body_binding(type_as_written: &str) -> BodyBinding {
    let text = type_as_written.replace(' ', "");
    let head = head_segment(&text);
    let payload = text
        .split_once('<')
        .map(|(_, rest)| rest.trim_end_matches('>'))
        .unwrap_or_default();

    match head {
        "Option" | "Result" => body_binding(payload),
        "Json" | "Data" => BodyBinding::Json(payload.to_owned()),
        "Form" => BodyBinding::Form(payload.to_owned()),
        _ => BodyBinding::None,
    }
}

/// One handler argument of an annotated handler, with the type as written.
///
/// Every typed argument is kept, not only the guards: B2 compares a declared
/// parameter against the argument of the same name, and that argument need not be
/// a guard.
#[derive(Debug, Clone)]
pub struct HandlerArgument {
    /// The parameter name.
    pub ident: String,
    /// The type as written (`Option<bool>`, `Json<CreateDirAlbumData>`).
    pub ty: String,
    /// Where the parameter is written in the signature.
    pub span: proc_macro2::Span,
}

impl HandlerArgument {
    /// Is the argument an `Option<…>`?
    pub fn is_optional(&self) -> bool {
        type_is_optional(&self.ty)
    }

    /// What request body this argument binds, if any.
    pub fn body(&self) -> BodyBinding {
        body_binding(&self.ty)
    }
}

/// What a handler's route attribute binds: the path it serves, the names its
/// path and query parts bind, and the argument its body comes from.
///
/// Read from the same attribute utoipa reads it from, which is the whole point:
/// the route is what the annotation is checked against, so it has to be the same
/// route rather than a re-derivation of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Route {
    /// The route attribute's verb, e.g. `get` in `#[get("/path")]`.
    ///
    /// The token [`is_route_attribute`] matched, kept so a consumer of the
    /// parsed route can name the HTTP method without re-reading the attribute.
    pub verb: Option<String>,
    /// The route path as written, e.g. `/albums/<id>?<locate>`.
    pub path: Option<Located<String>>,
    /// The `<segment>` names of the path part, a trailing `..` removed.
    pub path_segments: Vec<String>,
    /// The `?<name>` names of the query part, a trailing `..` removed.
    pub query: Vec<String>,
    /// The argument `data = "<name>"` binds the body to.
    pub data: Option<Located<String>>,
}

/// Is this attribute a Rocket route attribute — `#[get("…")]`, `#[post("…", …)]`?
fn is_route_attribute(attribute: &Attribute) -> bool {
    attribute
        .path()
        .get_ident()
        .is_some_and(|ident| ROUTE_VERBS.contains(&ident.to_string().as_str()))
}

/// Read the route attribute of a handler, or `None` when it carries none.
fn route_attribute(handler: &ItemFn) -> Option<Route> {
    let attribute = handler
        .attrs
        .iter()
        .find(|attribute| is_route_attribute(attribute))?;
    let Meta::List(list) = &attribute.meta else {
        return None;
    };
    // `is_route_attribute` only matched a verb ident, so this is always a name.
    let verb = attribute.path().get_ident().map(ToString::to_string);
    let mut trees = list.tokens.clone().into_iter();
    let line = list.span().start().line;

    // `#[get("/path", data = "<body>")]`: the path is the first literal, and
    // every other argument is a `key = value` pair.
    let Some(TokenTree::Literal(path)) = trees.next() else {
        return None;
    };
    let path = literal_text(&path);
    let (segments, query) = route_names(&path);

    let mut data = None;
    while let Some(tree) = trees.next() {
        // Commas separate the arguments; a route attribute writes them after the
        // path, and the path may be followed by several of them.
        let TokenTree::Ident(key) = &tree else {
            continue;
        };
        let key_line = key.span().start().line;
        if key != "data" {
            continue;
        }
        // `data = "<argument>"`: the binding is a string literal, and the angle
        // brackets around the name are part of the literal, not tokens.
        if matches!(trees.next(), Some(TokenTree::Punct(punct)) if punct.as_char() == '=')
            && let Some(TokenTree::Literal(name)) = trees.next()
        {
            let name = literal_text(&name);
            data = Some(Located::new(
                name.trim_matches(['<', '>']).to_owned(),
                key_line,
            ));
        }
    }

    Some(Route {
        verb,
        path: Some(Located::new(path, line)),
        path_segments: segments,
        query,
        data,
    })
}

/// The `<segment>` names of a route path and the `?<name>` names of its query.
///
/// A partial-segment name is written `<name..>`; the `..` is Rocket's marker and
/// not part of the name the handler binds, so it is dropped. Anything after a
/// `?` is the query part, and a literal beside a dynamic name (`?<a>foo`) still
/// binds `a`.
fn route_names(path: &str) -> (Vec<String>, Vec<String>) {
    let (head, tail) = path.split_once('?').unwrap_or((path, ""));
    let segments = dynamic_names(head.split('/'));
    let query = dynamic_names(tail.split('&'));
    (segments, query)
}

/// Every `<name>` in these fragments, with Rocket's `..` marker removed.
fn dynamic_names<'a>(fragments: impl Iterator<Item = &'a str>) -> Vec<String> {
    fragments
        .filter_map(|fragment| {
            let start = fragment.find('<')? + 1;
            let end = fragment[start..].find('>')? + start;
            Some(fragment[start..end].trim_end_matches('.').to_owned())
        })
        .collect()
}

/// A function carrying a `#[utoipa::path]` annotation, with its annotation, doc
/// comment and route arguments resolved.
///
/// No `Debug`: `syn::Block` is only `Debug` under syn's `extra-traits` feature,
/// which this crate does not otherwise need.
#[derive(Clone)]
pub struct AnnotatedHandler {
    /// Path the source was read from, for finding text.
    pub file: String,
    /// The function name — a handler's identity in a finding.
    pub name: String,
    /// What the `#[utoipa::path(…)]` annotation declares.
    pub annotation: Annotation,
    /// The handler's doc comment, line by line. Empty when it carries none.
    pub doc: Vec<Located<String>>,
    /// The line the signature is written on. Private because it exists only to
    /// anchor a finding about the handler as a whole.
    sig_line: usize,
    /// Every typed argument of the signature, guards included.
    pub arguments: Vec<HandlerArgument>,
    /// What the route attribute binds, or `None` when the handler carries no
    /// route attribute.
    pub route: Option<Route>,
    /// The return type as written (`AppResult<Json<Widget>>`, `Status`,
    /// `()`), rendered the same way an argument's type is. P1 reads it.
    pub return_type: String,
    /// Every `ErrorKind::K` literal in the handler body, in source order.
    /// P3 translates them through the app-error map.
    pub body_error_kinds: Vec<Located<String>>,
    /// Every `Status::K` constant in the handler body, in source order. P1
    /// reads them only when the return type is `Status`.
    pub body_status_consts: Vec<Located<String>>,
    /// Every `Redirect::constructor` call in the handler body, in source
    /// order. P1 reads them only when the return type is `Redirect`.
    pub body_redirect_ctors: Vec<Located<String>>,
}

impl AnnotatedHandler {
    /// The handler argument called `name`, if it binds one.
    pub fn argument(&self, name: &str) -> Option<&HandlerArgument> {
        self.arguments
            .iter()
            .find(|argument| argument.ident == name)
    }

    /// The request body the route binds, as `(the argument's type, the body)`.
    ///
    /// `None` when the route declares no `data = "…"` argument, when the named
    /// argument is not one of the signature's, or when the argument binds no body.
    pub fn route_body(&self) -> Option<&HandlerArgument> {
        let data = self.route.as_ref()?.data.as_ref()?;
        let argument = self.argument(&data.value)?;
        (!matches!(argument.body(), BodyBinding::None)).then_some(argument)
    }

    /// How many lines the doc comment's first paragraph runs, which is the text
    /// utoipa derives `summary` from.
    ///
    /// The paragraph ends at the first blank doc line, so a doc comment with no
    /// blank line at all is one paragraph however long it is.
    pub fn summary_lines(&self) -> usize {
        self.doc
            .iter()
            .take_while(|line| !line.value.is_empty())
            .count()
    }

    /// The line the signature is written on, which is where a reader
    /// looks when the handler has nothing else to point at.
    fn signature_line(&self) -> usize {
        self.sig_line
    }
}

/// A source file that could not be read or parsed.
///
/// A swallowed read or parse error would report a clean tree the scan never
/// looked at, so it is reported instead and ends the run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanError {
    /// Path as written by the scan, relative to the source root.
    pub file: String,
    /// What went wrong, prefixed with what was being attempted.
    pub message: String,
}

impl fmt::Display for ScanError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.file, self.message)
    }
}

/// Everything one scan of a source root produced.
///
/// The counts are part of the result rather than of the report the caller
/// prints: they are what pins the scan's coverage, so a walk that silently stops
/// finding annotations fails instead of reporting a tree it never read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TreeReport {
    /// The root that was scanned, as the caller named it.
    pub source_root: PathBuf,
    /// How many `.rs` files were read.
    pub files_scanned: usize,
    /// Every annotated handler found, in scan order.
    pub handlers: Vec<HandlerSummary>,
    /// Every rule violation, in scan order.
    pub findings: Vec<Finding>,
    /// Guards whose `FromRequest` outcome status is computed rather than a
    /// literal `Status` constant, sorted — the P2 scope limit, pinned by the
    /// router-tree test so a new one is a decision rather than a silent skip.
    pub dynamic_guards: Vec<String>,
    /// Every guard the scan resolved an `impl FromRequest for …` for, sorted.
    ///
    /// P2 and P4 look guards up by name and skip what they do not find, so a
    /// guard whose impl moves out of the scanned tree would narrow both rules
    /// without a finding. The router-tree test pins this set so the move fails
    /// a named assertion instead.
    pub resolved_guards: Vec<String>,
}

impl TreeReport {
    /// Did the rules pass over everything scanned?
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }

    /// How many annotated handlers the scan saw — the number a floor is checked
    /// against.
    pub fn annotated_handlers(&self) -> usize {
        self.handlers.len()
    }

    /// Check the scan against a floor of annotated handlers.
    ///
    /// The floor is the tool's own blindness check. A walk that stops descending
    /// produces exactly the report a clean tree produces, so a scan below the
    /// floor must not be reported as clean — see [`CoverageShortfall`].
    pub fn check_coverage(&self, expected_at_least: usize) -> Result<(), CoverageShortfall> {
        if self.annotated_handlers() >= expected_at_least {
            return Ok(());
        }
        Err(CoverageShortfall {
            observed: self.annotated_handlers(),
            expected: expected_at_least,
        })
    }
}

/// The scan saw fewer annotated handlers than the floor it was run with.
///
/// This is not a defect in the source tree: it means the scan cannot back the
/// claim it is about to make. A walk that stopped descending, or a path filter
/// that no longer matches, yields the same empty report as a tree with nothing
/// to report — which is the failure this tool exists to prevent, so it is raised
/// as one rather than as a clean run.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoverageShortfall {
    /// How many annotated handlers the scan did see.
    pub observed: usize,
    /// The floor the run was given.
    pub expected: usize,
}

impl fmt::Display for CoverageShortfall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the scan found {} annotated handler(s), fewer than the expected minimum of {}: \
             a narrowed file walk is the likely cause, so the tree has not been checked as \
             far as it should have been",
            self.observed, self.expected
        )
    }
}

/// What a handler contributes to a [`TreeReport`]: its source location and name,
/// the route it serves, the tag and arguments its operation publishes, and the
/// declaration counts used by the annotation checks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HandlerSummary {
    /// Path the source was read from.
    pub file: String,
    /// The function name.
    pub name: String,
    /// The route attribute's verb as written, e.g. `get` — `None` when the
    /// handler carries no route attribute.
    pub verb: Option<String>,
    /// The route attribute's path as written, e.g. `/albums/<id>?<locate>` —
    /// `None` when the handler carries no route attribute.
    pub path: Option<String>,
    /// The annotation's first tag — the section the reference files it under.
    pub tag: Option<String>,
    /// The handler arguments in signature order: `(name, is_optional)`.
    pub arguments: Vec<(String, bool)>,
    /// How many parameters the annotation declares in the form B1, B2 and B5 read.
    pub declared_parameters: usize,
    /// How many parameters the annotation declares in a form they do not read.
    /// Pinned so that the first `IntoParams` struct in the tree fails a test
    /// rather than quietly narrowing the rules.
    pub unread_parameters: usize,
    /// How many request bodies the annotation declares.
    pub request_bodies: usize,
    /// How many of those declarations B3 compares against the route binding.
    ///
    /// Declarations that are not comparable — `request_body = Value`, a form
    /// body, a binding that is not `Json` — do not count. Pinned in the
    /// router-tree test so B3's comparisons cannot shrink to nothing while the
    /// declaration count holds: under a clean tree, compared == matched.
    pub bodies_compared: usize,
}

/// Does this attribute spell `#[utoipa::path(...)]`?
fn is_utoipa_path(attribute: &Attribute) -> bool {
    let segments = &attribute.path().segments;
    segments.len() == 2 && segments[0].ident == "utoipa" && segments[1].ident == "path"
}

/// The last path segment of a type, when the type is written as a path.
///
/// `Option<GuardAdmin>` is not a path type and yields `None`; `GuardResult<X>` is
/// read from its head segment, which is all the rules need.
fn type_head_segment(ty: &Type) -> Option<&syn::Ident> {
    match ty {
        Type::Path(path) => path.path.segments.last().map(|s| &s.ident),
        _ => None,
    }
}

/// Render a type as written, so a finding names the guard rather than a
/// position in a signature: `GuardResult<GuardAdmin>`, `GuardAdmin`.
fn type_text(ty: &Type) -> String {
    if let Type::Tuple(tuple) = ty
        && tuple.elems.is_empty()
    {
        return "()".to_owned();
    }
    let Type::Path(path) = ty else {
        return type_head_segment(ty).map_or_else(|| "?".to_owned(), ToString::to_string);
    };
    if path.qself.is_some() {
        return "?".to_owned();
    }
    let head: Vec<String> = path
        .path
        .segments
        .iter()
        .map(|segment| segment.ident.to_string())
        .collect();
    let payload = match path.path.segments.last().map(|s| &s.arguments) {
        Some(PathArguments::AngleBracketed(arguments)) => arguments.args.iter().find_map(|arg| {
            if let GenericArgument::Type(inner) = arg {
                Some(inner)
            } else {
                None
            }
        }),
        _ => None,
    };
    match payload {
        Some(inner) => format!("{}<{}>", head.join("::"), type_text(inner)),
        None => head.join("::"),
    }
}

/// Read every typed argument of one function's signature.
///
/// Patterns that are not a plain name are skipped: a handler that destructures
/// its parameters binds nothing a rule can name, and it cannot be one of this
/// repository's handlers.
fn handler_arguments(handler: &ItemFn) -> Vec<HandlerArgument> {
    handler
        .sig
        .inputs
        .iter()
        .filter_map(|arg| match arg {
            FnArg::Typed(typed) => Some((typed.pat.as_ref(), &typed.ty)),
            FnArg::Receiver(_) => None,
        })
        .filter_map(|(pat, ty)| {
            let ident = match pat {
                Pat::Ident(pat_ident) => &pat_ident.ident,
                _ => return None,
            };
            Some(HandlerArgument {
                ident: ident.to_string(),
                ty: type_text(ty),
                span: pat.span(),
            })
        })
        .collect()
}

/// Collect the `#[utoipa::path]`-annotated functions of a parsed file.
pub fn annotated_handlers(file: &str, source: &str, parsed: &syn::File) -> Vec<AnnotatedHandler> {
    parsed
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Fn(handler) => Some(handler),
            _ => None,
        })
        .filter(|handler| handler.attrs.iter().any(is_utoipa_path))
        .map(|handler| {
            let arguments = handler_arguments(handler);
            let return_type = match &handler.sig.output {
                syn::ReturnType::Default => "()".to_owned(),
                syn::ReturnType::Type(_, ty) => type_text(ty),
            };
            let signals = body_signals(handler, source);
            AnnotatedHandler {
                file: file.to_owned(),
                name: handler.sig.ident.to_string(),
                annotation: Annotation::parse(
                    handler
                        .attrs
                        .iter()
                        .find(|attribute| is_utoipa_path(attribute))
                        .expect("the handler was filtered on carrying this attribute"),
                ),
                doc: doc_comment(handler),
                sig_line: handler.sig.span().start().line,
                arguments,
                route: route_attribute(handler),
                return_type,
                body_error_kinds: signals.error_kinds,
                body_status_consts: signals.status_consts,
                body_redirect_ctors: signals.redirect_ctors,
            }
        })
        .collect()
}

/// Parse one source file and return its `#[utoipa::path]`-annotated functions.
pub fn handlers_in_file(file: &str, source: &str) -> Result<Vec<AnnotatedHandler>, syn::Error> {
    let parsed: syn::File = syn::parse_file(source)?;
    Ok(annotated_handlers(file, source, &parsed))
}

/// The pattern signals read from one handler's body, in source order.
struct BodySignals {
    /// `ErrorKind::K` literals, which P3 maps through the app-error map.
    error_kinds: Vec<Located<String>>,
    /// `Status::K` constants, which P1 reads for a `Status` return.
    status_consts: Vec<Located<String>>,
    /// `Redirect::constructor` calls, which P1 reads for a `Redirect` return.
    redirect_ctors: Vec<Located<String>>,
}

/// The `ErrorKind::`, `Status::` and `Redirect::` signals written in a
/// handler's body, each with the line it appears on.
///
/// Read from the source text between the block's line bounds, with comments and
/// string literals blanked out first (positions preserved), so a mention inside
/// prose cannot count as a signal. A pattern inside a raw string containing
/// quotes could blank past its end — no such string carries one of these
/// patterns today, and the consequence is a missed signal, not a false one.
fn body_signals(handler: &ItemFn, source: &str) -> BodySignals {
    let start = handler.block.span().start().line;
    let end = handler.block.span().end().line;
    let text = line_slice(source, start, end);
    let code = blank_strings_and_comments(text);
    let offset_line = start.saturating_sub(1);
    BodySignals {
        error_kinds: patterns_in(&code, "ErrorKind::", offset_line),
        status_consts: patterns_in(&code, "Status::", offset_line),
        redirect_ctors: patterns_in(&code, "Redirect::", offset_line),
    }
}

/// Every `prefix`-followed identifier in `code`, with the 1-based line it sits
/// on (`offset_line` lines precede `code`).
fn patterns_in(code: &str, prefix: &str, offset_line: usize) -> Vec<Located<String>> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = code[from..].find(prefix) {
        let start = from + at + prefix.len();
        let end = ident_end(code, start);
        if end == start {
            from = start + 1;
            continue;
        }
        let line = offset_line + 1 + code[..start].matches('\n').count();
        found.push(Located::new(code[start..end].to_owned(), line));
        from = end;
    }
    found
}

/// Name a source file for a finding, relative to the source root.
///
/// Without this a finding would carry the absolute path of whichever worktree
/// the scan ran in, which differs between machines and between a local run and
/// CI. The root itself has no relative name, so it is named as the caller named
/// it — that is the path in an error about the root not being readable.
pub fn relative_name(path: &Path, source_root: &Path) -> String {
    let relative = path.strip_prefix(source_root).unwrap_or(path);
    let named = if relative.as_os_str().is_empty() {
        source_root
    } else {
        relative
    };
    named.to_string_lossy().replace('\\', "/")
}

/// A1 — the annotation restates neither the route's path nor its verb.
///
/// With `rocket_extras` enabled, utoipa derives both from the route attribute,
/// so neither is needed to document the operation. What the annotation adds is a
/// second copy of a fact the route already states, and nothing compares the two
/// copies: the only thing a restatement can do is rot.
fn restated_route(handler: &AnnotatedHandler) -> Vec<Finding> {
    let mut findings = Vec::new();

    if let Some(path) = &handler.annotation.path {
        findings.push(Finding::at(
            &handler.file,
            path.line,
            &handler.name,
            &format!(
                "the annotation declares path = \"{}\", but rocket_extras derives the \
                 path from the route attribute, so a restatement can only be a duplicate \
                 that can rot",
                path.value
            ),
        ));
    }

    if let Some(verb) = &handler.annotation.verb {
        findings.push(Finding::at(
            &handler.file,
            verb.line,
            &handler.name,
            &format!(
                "the annotation names the verb {} as a bare argument, but \
                 rocket_extras derives the verb from the route attribute, so a \
                 restatement can only be a duplicate that can rot",
                verb.value
            ),
        ));
    }

    findings
}

/// A2 — `responses(…)` is present and declares at least one entry.
///
/// utoipa invents no response, so an annotation without them produces an
/// operation that documents nothing it can answer. An empty `responses()` is the
/// same defect spelled differently and is reported separately, because it reads
/// as though responses had been considered.
fn responses_declared(handler: &AnnotatedHandler) -> Vec<Finding> {
    match &handler.annotation.responses {
        Some(entries) if entries.value > 0 => Vec::new(),
        Some(entries) => vec![Finding::at(
            &handler.file,
            entries.line,
            &handler.name,
            "the annotation declares responses() with no entry, and utoipa invents no \
             response, so the operation documents nothing it can answer",
        )],
        None => vec![Finding::at(
            &handler.file,
            handler.signature_line(),
            &handler.name,
            "the annotation declares no responses, and utoipa invents no response, so \
             the operation documents nothing it can answer",
        )],
    }
}

/// A3 — exactly one `tag`, and it is one of [`vocabulary`]'s.
///
/// The tag is what the generated reference groups operations by, so a missing or
/// misspelled one files the operation nowhere a reader looks. The vocabulary is
/// [`TAGS_JSON`], one file this crate reads; the guide's "Tag conventions" table
/// and the spec's global tags are its mirrors, checked against it by tests. The
/// tool owns the list because a document linter is not adopted.
///
/// The rule is absolute: every annotated operation declares one tag, with no
/// exemptions for routes the published document drops. `internal` is how such an
/// operation says so — a vocabulary entry, not a hole in the rule — so the
/// surface that is stripped from the committed artifact is still declared in the
/// same shape as everything else, and a reader of the tree can see it in the
/// place a reader looks for it.
fn one_vocabulary_tag(handler: &AnnotatedHandler) -> Vec<Finding> {
    match handler.annotation.tags.as_slice() {
        [] => vec![Finding::at(
            &handler.file,
            handler.signature_line(),
            &handler.name,
            "the annotation declares no tag, so the operation is filed nowhere in the \
             generated reference; take one from the vocabulary in \
             utils/openapi-sanity/tags.json",
        )],
        [tag]
            if vocabulary()
                .iter()
                .any(|entry| entry.name == tag.value.as_str()) =>
        {
            Vec::new()
        }
        [tag] => vec![Finding::at(
            &handler.file,
            tag.line,
            &handler.name,
            &format!(
                "the annotation declares the tag \"{}\", which is not one of the {} in \
                 utils/openapi-sanity/tags.json ({}); a tag outside the vocabulary \
                 files the operation outside every section of the reference",
                tag.value,
                vocabulary().len(),
                vocabulary()
                    .iter()
                    .map(|entry| entry.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )],
        tags => vec![Finding::at(
            &handler.file,
            tags[0].line,
            &handler.name,
            &format!(
                "the annotation declares {} tags ({}), but the house rule is exactly one \
                 tag per operation, so the reference would file it under all of them",
                tags.len(),
                tags.iter()
                    .map(|tag| format!("\"{}\"", tag.value))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        )],
    }
}

/// A4 — the handler carries a doc comment.
///
/// utoipa derives `summary` and `description` from it and the reference renders
/// both, so a handler without one is an operation with no text in the generated
/// documentation — invisible in the document, and invisible in review of the
/// document, because the document looks complete.
fn doc_comment_present(handler: &AnnotatedHandler) -> Vec<Finding> {
    if !handler.doc.is_empty() {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        handler.signature_line(),
        &handler.name,
        "the handler carries no doc comment, and summary and description are derived \
         from it, so the operation reaches the generated reference with neither",
    )]
}

/// A5 — the doc comment's first paragraph is one line.
///
/// That paragraph is the operation's `summary`, and `widdershins` renders the
/// summary as the reference's heading. A paragraph of more than one line puts a
/// newline inside a markdown heading, which splits it. This was measured on this
/// repository's own document, not adopted as a style opinion.
fn one_line_summary(handler: &AnnotatedHandler) -> Vec<Finding> {
    let Some(first_line) = handler.doc.first() else {
        return Vec::new();
    };
    let summary_lines = handler.summary_lines();
    if summary_lines == 1 {
        return Vec::new();
    }
    if summary_lines == 0 {
        return vec![Finding::at(
            &handler.file,
            first_line.line,
            &handler.name,
            "the doc comment's first paragraph is empty, so utoipa has no summary text to render",
        )];
    }
    let second_line = &handler.doc[1];
    // Anchored at the second line of the paragraph: that is where the heading
    // stops being a heading.
    vec![Finding::at(
        &handler.file,
        second_line.line,
        &handler.name,
        &format!(
            "the doc comment's first paragraph must be one line, and it is the \
             operation's summary, which the reference renders as a heading; a heading \
             must be one line, and this paragraph is {} line(s)",
            handler.summary_lines()
        ),
    )]
}

/// A6 — the annotation sets no `operation_id`.
///
/// utoipa derives it from the function name, and every other name in the document
/// is either derived the same way or compared by `openapi-routes-match`. A
/// hand-set `operation_id` is the one name nothing compares: it can be changed
/// without changing a route, and the parity check will not notice.
fn no_hand_set_operation_id(handler: &AnnotatedHandler) -> Vec<Finding> {
    handler
        .annotation
        .operation_id
        .as_ref()
        .map_or_else(Vec::new, |id| {
            vec![Finding::at(
                &handler.file,
                id.line,
                &handler.name,
                &format!(
                    "the annotation sets operation_id = \"{}\", which utoipa otherwise derives \
                 from the function name; a hand-set one is the only name in the document \
                 that nothing compares",
                    id.value
                ),
            )]
        })
}

/// A7 — the annotation sets neither `summary` nor `description`.
///
/// utoipa derives both from the doc comment: `summary` from its first paragraph
/// and `description` from the rest. A hand-set one is therefore the same prose
/// twice, and the two copies are compared by nothing — the same argument as A6,
/// where the derived name is the only one a consumer can predict. A7 exists
/// because A5's premise is false without it: while an annotation may set
/// `summary`, "the first paragraph *is* the summary" does not hold, and A5 would
/// be reporting a defect the document does not have.
///
/// A7 does not extend to a per-response `description`, which is how a status
/// code's text is written and is not derived from anything.
fn no_hand_set_prose(handler: &AnnotatedHandler) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (key, declared) in [
        ("summary", &handler.annotation.summary),
        ("description", &handler.annotation.description),
    ] {
        let Some(declared) = declared else {
            continue;
        };
        findings.push(Finding::at(
            &handler.file,
            declared.line,
            &handler.name,
            &format!(
                "the annotation sets {key} = \"{}\", which utoipa otherwise derives from the \
                 doc comment; a hand-set one is prose written twice beside itself, and \
                 nothing compares the two copies",
                declared.value
            ),
        ));
    }
    findings
}

/// A9 — fail closed on every annotation form the parser does not model.
///
/// The annotation grammar belongs to utoipa, and [`Annotation::parse`] reads it
/// far enough for the shape rules — a spelling it does not model would reach no
/// rule at all, so section A would report a check it never performed. The parser
/// therefore records the top-level arguments it skips instead of dropping them,
/// and this rule reports each at its own line: `method(…)`, `tags([…])` and
/// `context_path` are spellings utoipa's own parser accepts beside the ones
/// section A reads, so an annotation carrying them must not pass as checked.
///
/// A `request_body = …` value whose schema cannot be read is reported here too,
/// where [`declared_body_matches_binding`] skips it in silence — the declaration
/// would otherwise sit inside a clean report, compared by nothing. `Option<T>`
/// is read: the wrapper decides `required` while `T` is the published schema,
/// so B3 compares the inner type. The `request_body(…)` group form is not a
/// finding: its media type is read (B4 checks it), and a form payload has no
/// nameable schema to compare, which B3 states as a limit rather than a
/// verification.
///
/// Bare tokens are not flagged: utoipa rejects an identifier outside its own
/// list at compile time, so a compiling annotation cannot carry one, and that
/// rejection belongs to the compile gate.
fn unsupported_annotation_form(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    let mut findings: Vec<_> = annotation
        .unsupported
        .iter()
        .map(|argument| {
            Finding::at(
                &handler.file,
                argument.line,
                "unsupported_annotation_form",
                &format!(
                    "the annotation passes `{}`, a top-level argument this checker does not \
                     read; an unmodeled argument reaches no rule, so a clean report would \
                     claim a check that never ran",
                    argument.value
                ),
            )
        })
        .collect();
    if let Some(Located {
        value: DeclaredBody::Unsupported(spelling),
        line,
    }) = &annotation.request_body
    {
        findings.push(Finding::at(
            &handler.file,
            *line,
            "unsupported_annotation_form",
            &format!(
                "the annotation declares `request_body = {spelling}`, a spelling this checker \
                 cannot read a schema from; B3 skips a body it cannot compare, so the \
                 unreadable declaration would go unreported"
            ),
        ));
    }
    findings
}

/// S1 — `x-picasu-auth` metadata without a `security(...)` declaration.
///
/// The extension claims authorization semantics for the operation, so the
/// annotation must also publish the document half of the claim. `security(())`
/// is the explicitly-public form; absence is not a quieter public, it is an
/// unpublished claim.
fn auth_metadata_without_security(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    if annotation.auth_extensions.is_empty() || annotation.has_security.is_some() {
        return Vec::new();
    }
    annotation
        .auth_extensions
        .iter()
        .map(|extension| {
            Finding::at(
                &handler.file,
                extension.line,
                "auth_metadata_without_security",
                "the annotation declares `x-picasu-auth` metadata but no `security(...)`, so \
                 the model claims semantics the document does not publish; declare \
                 `security(...)` (`security(())` for explicitly public operations)",
            )
        })
        .collect()
}

/// S1 reverse — `security(...)` without `x-picasu-auth` metadata.
///
/// The pairing runs both ways: a declaration the model does not describe is
/// a claim no checker compares against the guards. Unannotated handlers are
/// out of scope (S7 only constrains the declaration they do carry), as are
/// `internal`-tagged test probes — they never reach the published document.
fn security_without_metadata(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    if annotation.tags.iter().any(|tag| tag.value == "internal") {
        return Vec::new();
    }
    if annotation.auth_extensions.is_empty()
        && let Some(security) = &annotation.has_security
    {
        return vec![Finding::at(
            &handler.file,
            security.line,
            "security_without_metadata",
            "the annotation declares `security(...)` but no `x-picasu-auth` metadata, so \
             the document publishes requirements the model does not describe; declare the \
             `x-picasu-auth` extension or remove the declaration",
        )];
    }
    Vec::new()
}

/// The security-requirement groups a guard's `FromRequest` impl accepts, as a
/// list of alternatives. An empty list means the guard contributes no scheme
/// (for example `GuardMutate` and `GuardReauth`) and is excluded from
/// derivation.
fn guard_security_groups(guard: &str) -> Option<Vec<BTreeSet<String>>> {
    match guard {
        "GuardAdmin" | "GuardUser" => Some(vec![BTreeSet::from(["cookie_jwt".to_owned()])]),
        "GuardPresenter" => Some(vec![
            BTreeSet::from(["album_id".to_owned(), "share_id".to_owned()]),
            BTreeSet::from(["cookie_jwt".to_owned()]),
        ]),
        "GuardSnapshot" | "GuardHash" | "GuardHashOriginal" | "GuardRenewHash" => {
            Some(vec![BTreeSet::from(["bearer_token".to_owned()])])
        }
        "GuardMutate" | "GuardReauth" => Some(Vec::new()),
        _ => None,
    }
}

fn render_security_groups(groups: &BTreeSet<BTreeSet<String>>) -> String {
    let mut parts = Vec::new();
    for group in groups {
        if group.is_empty() {
            parts.push("()".to_owned());
        } else {
            parts.push(format!(
                "{{{}}}",
                group.iter().cloned().collect::<Vec<_>>().join(", ")
            ));
        }
    }
    if parts.is_empty() {
        "(none)".to_owned()
    } else {
        parts.join(" | ")
    }
}

/// S2 — `security(...)` scheme groups vs. the guards in the signature.
fn security_guard_mismatch(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    let Some(declared) = &annotation.security_groups else {
        return Vec::new();
    };

    let mut expected: BTreeSet<BTreeSet<String>> = BTreeSet::new();
    let mut has_contributing = false;
    let mut seen = BTreeSet::new();
    for ident in guard_idents(handler) {
        if !seen.insert(ident.to_owned()) {
            continue;
        }
        let Some(groups) = guard_security_groups(ident) else {
            continue;
        };
        if groups.is_empty() {
            continue;
        }
        has_contributing = true;
        for group in groups {
            expected.insert(group);
        }
    }
    if !has_contributing {
        expected.insert(BTreeSet::new());
    }

    let declared_set: BTreeSet<BTreeSet<String>> = declared.value.iter().cloned().collect();
    if declared_set == expected {
        return Vec::new();
    }

    vec![Finding::at(
        &handler.file,
        declared.line,
        "security_guard_mismatch",
        &format!(
            "security(...) does not match the handler's guards: expected {}, declared {}",
            render_security_groups(&expected),
            render_security_groups(&declared_set)
        ),
    )]
}

/// S5 — `GuardMutate` in the signature requires a declared 405.
///
/// The guard answers 405 on a locked server, so an operation that carries it
/// must document the rejection. The rule keys off the signature alone, so it
/// fires even when the guard's `FromRequest` impl is not in the scanned tree.
fn readonly_without_405(handler: &AnnotatedHandler) -> Vec<Finding> {
    if !guard_idents(handler).any(|ident| ident == "GuardMutate") {
        return Vec::new();
    }
    if handler.annotation.statuses.is_empty() {
        return Vec::new();
    }
    let declared = declared_codes(handler);
    if declared.contains(&405) {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        responses_line(handler),
        "readonly_without_405",
        "GuardMutate can answer 405, but responses() does not declare it",
    )]
}

/// S6 — `GuardReauth` in the signature requires the doc comment to name the
/// `X-Picasu-Password` header.
///
/// The guard reads the password from that header, and B1 skips headers (no
/// route binding), so `params(...)` cannot carry it; the doc comment is the
/// only human-readable surface utoipa renders for it. The rule keys off the
/// signature alone, so it fires even when the guard's `FromRequest` impl is
/// not in the scanned tree.
fn reauth_without_header(handler: &AnnotatedHandler) -> Vec<Finding> {
    if !guard_idents(handler).any(|ident| ident == "GuardReauth") {
        return Vec::new();
    }
    if handler.doc.is_empty() {
        return Vec::new();
    }
    let names_header = handler.doc.iter().any(|line| {
        line.value
            .to_ascii_lowercase()
            .contains("x-picasu-password")
    });
    if names_header {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        handler
            .doc
            .first()
            .map(|line| line.line)
            .unwrap_or(handler.signature_line()),
        "reauth_without_header",
        "GuardReauth requires the X-Picasu-Password header, but the doc comment does not name it",
    )]
}

/// S7 — the public/explicit boundary.
///
/// A handler's guards decide whether it enforces credentials. The document's
/// `security(...)` declaration must agree: a handler with a contributing guard
/// must declare `security(...)` (otherwise the credentials it enforces are
/// unpublished), and a handler with no contributing guard is public and must
/// say so explicitly through `security(())` rather than leaving the declaration
/// absent or non-empty.
fn public_explicit_boundary(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;

    let has_contributing = guard_idents(handler)
        .any(|ident| guard_security_groups(ident).is_some_and(|groups| !groups.is_empty()));

    if has_contributing {
        if annotation.security_groups.is_none() {
            return vec![Finding::at(
                &handler.file,
                handler.signature_line(),
                "undeclared_auth",
                "the handler enforces credentials the document does not publish",
            )];
        }
        return Vec::new();
    }

    // No contributing guard: public must be explicit.
    if let Some(declared) = &annotation.security_groups {
        let is_explicit_public =
            declared.value.len() == 1 && declared.value.first().is_some_and(BTreeSet::is_empty);
        if !is_explicit_public {
            return vec![Finding::at(
                &handler.file,
                declared.line,
                "implicit_public",
                "public must be explicit via `security(())`",
            )];
        }
    }
    Vec::new()
}

/// S8 — the declared guard set must be the handler's guard set.
///
/// Every other rule reads the handler signature (S2 schemes, S5 405, S6
/// header, S7 public boundary) or a single field (S3 token typs), so the
/// `guards` array itself is compared to nothing: a stale entry would render a
/// role in the matrix and drive the derived probes while the code disagrees.
fn guard_set_mismatch(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    if annotation.auth_extensions.is_empty() {
        return Vec::new();
    }
    let Some(declared) = &annotation.guard_names else {
        return vec![Finding::at(
            &handler.file,
            annotation
                .auth_extensions
                .first()
                .map_or(0, |extension| extension.line),
            "guard_metadata_unreadable",
            "the extension declares no readable `guards` array, so nothing compares the \
             declared guard set with the handler signature; declare `\"guards\": [...]`",
        )];
    };

    let expected: BTreeSet<&str> = guard_idents(handler)
        .filter(|ident| guard_security_groups(ident).is_some())
        .collect();
    let declared_set: BTreeSet<&str> = declared.value.iter().map(String::as_str).collect();
    if expected == declared_set {
        return Vec::new();
    }

    vec![Finding::at(
        &handler.file,
        declared.line,
        "guard_set_mismatch",
        &format!(
            "the extension declares guards {}, but the handler signature carries {}; every \
             other rule reads the signature, so only this one can catch a drifted array",
            render_name_set(&declared_set),
            render_name_set(&expected),
        ),
    )]
}

/// A set of guard names as `{A, B}`, sorted so the message is stable.
fn render_name_set(names: &BTreeSet<&str>) -> String {
    format!(
        "{{{}}}",
        names.iter().copied().collect::<Vec<_>>().join(", ")
    )
}

/// S9 — the declared role constraint must follow the guards.
///
/// `admin` is what the matrix renders as the role and what the negative matrix
/// asserts behaviourally, so a stale value misdescribes the route while every
/// other static rule reads the signature and stays silent.
fn admin_role_mismatch(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    let Some(declared) = &annotation.admin_role else {
        return Vec::new();
    };
    let guards: BTreeSet<&str> = guard_idents(handler)
        .filter(|ident| guard_security_groups(ident).is_some())
        .collect();
    let expected = if guards.contains("GuardAdmin") {
        "admin"
    } else if guards.contains("GuardUser") || guards.contains("GuardPresenter") {
        "any"
    } else {
        "none"
    };
    if declared.value == expected {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        declared.line,
        "admin_role_mismatch",
        &format!(
            "the extension declares admin = {:?}, but the handler's guards make it {:?}; the \
             matrix renders this value and the negative matrix asserts it",
            declared.value, expected
        ),
    )]
}

/// Effect classes the model recognises.
const EFFECT_VOCAB: [&str; 4] = ["read", "write", "manage", "control"];

/// S10 — the declared effect class must be one the guards can support.
///
/// `write` promises that read-only mode blocks the operation, so it requires
/// the read-only gate; `manage` promises an administrative surface, so it
/// requires the admin role. `read` is exhaustive: an operation that mutates is
/// not also a read.
fn effects_consistency(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    let Some(effects) = &annotation.effects else {
        return Vec::new();
    };
    let guards: BTreeSet<&str> = guard_idents(handler)
        .filter(|ident| guard_security_groups(ident).is_some())
        .collect();
    let declared: BTreeSet<&str> = effects.value.iter().map(String::as_str).collect();
    let mut findings = Vec::new();

    for unknown in declared
        .iter()
        .filter(|value| !EFFECT_VOCAB.contains(value))
    {
        findings.push(Finding::at(
            &handler.file,
            effects.line,
            "effects_unknown",
            &format!(
                "the extension declares the effect {unknown:?}, which is not one of \
                 {EFFECT_VOCAB:?}"
            ),
        ));
    }
    if declared.contains("read") && declared.len() > 1 {
        findings.push(Finding::at(
            &handler.file,
            effects.line,
            "effects_mixed",
            "the extension declares `read` together with a mutating effect, so the class \
             cannot say whether the operation changes state",
        ));
    }
    if declared.contains("write") && !guards.contains("GuardMutate") {
        findings.push(Finding::at(
            &handler.file,
            effects.line,
            "write_requires_mutate",
            "the extension declares the `write` effect, but the handler carries no \
             GuardMutate, so read-only mode would not block it",
        ));
    }
    let waived: BTreeSet<&str> = annotation
        .waivers
        .as_ref()
        .map(|waivers| {
            waivers
                .value
                .iter()
                .map(|(rule, _)| rule.as_str())
                .collect()
        })
        .unwrap_or_default();
    if declared.contains("manage") && !guards.contains("GuardMutate") && !waived.contains("AUTH-12")
    {
        findings.push(Finding::at(
            &handler.file,
            effects.line,
            "manage_requires_mutate",
            "the extension declares the `manage` effect, but the handler carries no \
             GuardMutate, so read-only mode would not block it; guard it or waive AUTH-12 \
             with the reason it must stay available",
        ));
    }
    if declared.contains("manage")
        && annotation
            .admin_role
            .as_ref()
            .map(|role| role.value.as_str())
            != Some("admin")
    {
        findings.push(Finding::at(
            &handler.file,
            effects.line,
            "manage_requires_admin",
            "the extension declares the `manage` effect, but the handler is not \
             admin-guarded, so a non-admin or share caller could manage the server",
        ));
    }
    findings
}

/// S11 — a waiver must name a rule the operation is held to, say why, and
/// actually suppress something.
///
/// A waiver is how an exemption is written down instead of read out of a path
/// or a guard's absence. The three findings keep it honest: an unnamed rule is
/// not a waiver, an empty reason is not a reason, and a waiver that suppresses
/// nothing has outlived its cause.
fn waiver_consistency(handler: &AnnotatedHandler) -> Vec<Finding> {
    let annotation = &handler.annotation;
    let Some(waivers) = &annotation.waivers else {
        return Vec::new();
    };
    let invariants: BTreeSet<&str> = annotation
        .invariants
        .as_ref()
        .map(|values| values.value.iter().map(String::as_str).collect())
        .unwrap_or_default();
    let guards: BTreeSet<&str> = guard_idents(handler)
        .filter(|ident| guard_security_groups(ident).is_some())
        .collect();

    let mut findings = Vec::new();
    for (rule, reason) in &waivers.value {
        if !invariants.contains(rule.as_str()) {
            findings.push(Finding::at(
                &handler.file,
                waivers.line,
                "waiver_not_declared",
                &format!(
                    "the extension waives `{rule}`, but the operation does not declare that \
                     invariant; a waiver can only exempt a rule the operation is held to"
                ),
            ));
        }
        if reason.trim().is_empty() {
            findings.push(Finding::at(
                &handler.file,
                waivers.line,
                "waiver_missing_reason",
                &format!("the extension waives `{rule}` without a reason"),
            ));
        }
        // Today AUTH-12 is the one invariant backed by a conditional rule; a
        // waiver of it is stale once the read-only gate is present.
        if rule == "AUTH-12" && guards.contains("GuardMutate") {
            findings.push(Finding::at(
                &handler.file,
                waivers.line,
                "waiver_unused",
                "the extension waives `AUTH-12`, but the handler carries GuardMutate, so \
                 there is nothing to waive",
            ));
        }
    }
    findings
}

/// S12 — the extension's field set is closed and `fallback` names known
/// admission paths on a guard-backed handler.
///
/// `fallback` records the non-guard ways a handler may still admit the caller:
/// a registration invite in the body, the `allow_registration` knob, or the
/// empty-store bootstrap window. None of them is statically verifiable, so the
/// rule checks only what the annotation claims — the vocabulary, that a
/// declared fallback is not empty, and that it refines a guard path rather than
/// standing in for one. The closed field set keeps a renamed or retired field
/// from lingering as data no rule reads.
fn admission_fallback(handler: &AnnotatedHandler) -> Vec<Finding> {
    const FIELDS: &[&str] = &[
        "guards",
        "credentials",
        "admin",
        "shareScope",
        "effects",
        "invariants",
        "waivers",
        "fallback",
    ];
    const MECHANISMS: &[&str] = &[
        "registration-invite",
        "allow-registration",
        "bootstrap-window",
    ];

    let annotation = &handler.annotation;
    let mut findings = Vec::new();

    if let Some(fields) = &annotation.auth_fields {
        for field in &fields.value {
            if !FIELDS.contains(&field.as_str()) {
                findings.push(Finding::at(
                    &handler.file,
                    fields.line,
                    "unknown_auth_field",
                    &format!(
                        "`x-picasu-auth` carries `{field}`, which no rule reads; remove it or \
                         model it in the extension's field set"
                    ),
                ));
            }
        }
    }

    let Some(fallback) = &annotation.fallback else {
        return findings;
    };
    if fallback.value.is_empty() {
        findings.push(Finding::at(
            &handler.file,
            fallback.line,
            "empty_fallback",
            "the extension declares an empty `fallback`; omit the field when the guard path is \
             the only admission",
        ));
    }
    for value in &fallback.value {
        if !MECHANISMS.contains(&value.as_str()) {
            findings.push(Finding::at(
                &handler.file,
                fallback.line,
                "unknown_fallback",
                &format!(
                    "`{value}` is not an admission mechanism; the vocabulary is \
                     `registration-invite`, `allow-registration`, `bootstrap-window`"
                ),
            ));
        }
    }
    if annotation
        .guard_names
        .as_ref()
        .is_some_and(|guards| guards.value.is_empty())
    {
        findings.push(Finding::at(
            &handler.file,
            fallback.line,
            "fallback_without_guards",
            "the extension declares a `fallback`, but the handler has no contributing guard to \
             fall back from; a public operation admits everyone already",
        ));
    }
    findings
}

/// A1 to A7 and A9 of section A, B1 to B5 of section B, and S1, S2, S5, S6,
/// S7, S8, S9, S10, S11 and S12 of section S: every rule over one handler, in a
/// fixed order so a report reads the same way twice.
fn rules_over(handler: &AnnotatedHandler, derivations: &Derivations) -> Vec<Finding> {
    [
        restated_route(handler),
        responses_declared(handler),
        one_vocabulary_tag(handler),
        doc_comment_present(handler),
        one_line_summary(handler),
        no_hand_set_operation_id(handler),
        no_hand_set_prose(handler),
        unsupported_annotation_form(handler),
        declared_parameters_bind(handler),
        declared_optionality_agrees(handler),
        declared_body_matches_binding(handler),
        form_body_declares_multipart(handler),
        bound_parameters_are_described(handler),
        // Section P, in rule order: P1's finding must precede P4's when both
        // anchor the same line, which is what a success-code mismatch produces.
        success_statuses_declared(handler, derivations),
        guard_statuses_declared(handler, derivations),
        body_kind_statuses_declared(handler, derivations),
        declared_statuses_within_universe(handler, derivations),
        auth_metadata_without_security(handler),
        security_without_metadata(handler),
        security_guard_mismatch(handler),
        readonly_without_405(handler),
        reauth_without_header(handler),
        public_explicit_boundary(handler),
        guard_set_mismatch(handler),
        admin_role_mismatch(handler),
        effects_consistency(handler),
        waiver_consistency(handler),
        admission_fallback(handler),
    ]
    .concat()
}

/// B1 — every declared parameter's name is one the route actually binds.
///
/// `rocket_extras` derives a parameter for every argument the route binds, and
/// merges whatever the annotation declares on top. Nothing checks the other
/// direction, so an annotation can declare a parameter no route reads and the
/// document advertises it: a generated client sends it, the server ignores it.
///
/// A header or cookie is out of scope — a Rocket route attribute names neither,
/// so there is nothing to disagree with. So is a handler that carries no route
/// attribute at all: it is not mounted, which `--check-openapi` reports, and a
/// rule here would send the reader to a parameter instead.
fn declared_parameters_bind(handler: &AnnotatedHandler) -> Vec<Finding> {
    handler
        .annotation
        .params
        .iter()
        .filter_map(|declared| {
            let route = handler.route.as_ref()?;
            let (bound, written) = match declared.location {
                ParameterLocation::Path => (&route.path_segments, "path"),
                ParameterLocation::Query => (&route.query, "query"),
                ParameterLocation::Header | ParameterLocation::Cookie => return None,
            };
            if bound.iter().any(|name| name == &declared.name) {
                return None;
            }
            let path = route
                .path
                .as_ref()
                .map_or_else(String::new, |path| path.value.clone());
            Some(Finding::at(
                &handler.file,
                declared.line,
                &handler.name,
                &format!(
                    "the annotation declares the {written} parameter \"{}\", but the route \
                     binds no such {written} parameter: {}",
                    declared.name,
                    describe_route(path, written)
                ),
            ))
        })
        .collect()
}

/// What the route says its `{written}` part is, in the words a reader needs.
fn describe_route(path: String, written: &str) -> String {
    let (head, tail) = path.split_once('?').unwrap_or((&path, ""));
    match written {
        "path" => format!("its path is \"{head}\""),
        _ => match tail.is_empty() {
            true => format!("its path \"{head}\" declares no query part"),
            false => format!("its query part is \"?{tail}\""),
        },
    }
}

/// B2 — a declared parameter's documented `required` agrees with the handler
/// argument it names.
///
/// utoipa 5.5 has no `required` key in a parameter tuple — it rejects the
/// attribute as unknown — and derives the documented `required` from the declared
/// type alone: `Option<…>` is optional, anything else is required. So the two
/// optionalities that have to agree are the declared type's and the handler
/// argument's, and this compares them.
///
/// The dangerous direction is a declared `Option<T>` on a `T` argument: the
/// document says a caller may omit it, the route will not parse without it.
fn declared_optionality_agrees(handler: &AnnotatedHandler) -> Vec<Finding> {
    handler
        .annotation
        .params
        .iter()
        .filter_map(|declared| {
            let argument = handler.argument(&declared.name)?;
            if argument.is_optional() == declared.declared_optional {
                return None;
            }
            Some(Finding::at(
                &handler.file,
                declared.line,
                &handler.name,
                &format!(
                    "the annotation declares the parameter \"{}\" as {}, which utoipa documents \
                     as {}, but the handler binds it as {}, so the document and the route \
                     disagree about whether a caller may omit it",
                    declared.name,
                    declared.declared_type,
                    if declared.declared_optional {
                        "not required"
                    } else {
                        "required"
                    },
                    argument.ty
                ),
            ))
        })
        .collect()
}

/// The comparison B3 performs for one handler: the declaration's line and type
/// name, and the type the route binds, when the two are comparable at all.
///
/// `None` means there is nothing to compare: no route body, a non-`Json`
/// binding (a form body has no nameable schema; B4 checks its media type), no
/// declaration, a declaration the parser cannot read as a type name, or
/// `request_body = Value`, which declares no constraint. A declared `Option<T>`
/// reaches this comparison as `T`, since the wrapper only sets `required`. Both
/// [`declared_body_matches_binding`] and [`HandlerSummary::bodies_compared`]
/// read this one function, so the check and its coverage pin cannot disagree
/// about what counts as a comparison.
fn comparable_body(handler: &AnnotatedHandler) -> Option<(usize, String, String)> {
    let binding = handler.route_body()?;
    let BodyBinding::Json(bound) = binding.body() else {
        return None;
    };
    let declared = handler.annotation.request_body.as_ref()?;
    let name = declared.value.type_name()?;
    if declares_any_body(name) {
        return None;
    }
    Some((declared.line, name.to_owned(), bound))
}

/// B3 — a declared `request_body` names the type the route's `data = "…"` binds.
///
/// The declaration is the document's claim and the binding is what Rocket
/// parses; utoipa takes the declaration and never compares the two, so an
/// annotation can advertise a body the route will reject every time.
///
/// A declared `Option<T>` only decides the published `required`; its schema is
/// `T`, so B3 peels the wrapper before comparing the two.
///
/// Two stated limits, both properties of utoipa's grammar rather than choices:
///
/// - A **`Form<…>` binding is not compared.** Its payload carries `TempFile<'r>`
///   and a lifetime, so no schema type names it. B4 checks what can be checked
///   about a form body — the media type.
/// - **`request_body = Value` declares no constraint** and is not compared. It
///   is utoipa's "any body" and says nothing a route could contradict, so
///   comparing it would only reject a deliberate looseness. The other direction
///   is still a finding: naming a concrete type on a route that binds `Json<Value>`
///   is a claim about what the route parses, and it is false.
///
/// Types are compared by the last segment of their path, which is the name
/// utoipa publishes them under — see [`schema_name`].
fn declared_body_matches_binding(handler: &AnnotatedHandler) -> Vec<Finding> {
    let Some((line, name, bound)) = comparable_body(handler) else {
        return Vec::new();
    };
    if schema_name(&name) == schema_name(&bound) {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        line,
        &handler.name,
        &format!(
            "the annotation declares request_body = {name}, but the route binds the body as \
             Json<{bound}>, so the document advertises a schema the route never parses"
        ),
    )]
}

/// Does a declared request-body type say "any body"?
///
/// utoipa turns `Value` and `serde_json::Value` into an empty schema, which is the
/// specification's way of saying the body is unconstrained. A custom type whose
/// name merely ends in `Value` still has a concrete schema and is compared.
fn declares_any_body(type_as_written: &str) -> bool {
    matches!(
        type_as_written,
        "Value" | "serde_json::Value" | "::serde_json::Value"
    )
}

/// The name a type contributes to the document.
///
/// utoipa keys a component schema by the last segment of the type path, so
/// `crate::model::album::SetAlbumTitle` and `SetAlbumTitle` publish the same
/// schema and B3 compares them as the same type. Nothing in the tree has two
/// types that share a last segment and differ otherwise.
fn schema_name(type_as_written: &str) -> &str {
    let head = head_segment(type_as_written);
    head.rsplit("::").next().unwrap_or(head)
}

/// B4 — a `Form<…>` binding declares `multipart/form-data`.
///
/// A form endpoint takes `multipart/form-data`, and utoipa guesses
/// `application/json` for every named type that is not a primitive — so an
/// annotation that leaves the media type unsaid documents a JSON body for a route
/// that parses a multipart upload, and a generated client sends JSON to it. This
/// is the one rule of section B that fires on the real tree.
///
/// The rule asks the annotation to name the media type rather than reproducing
/// utoipa's guess: the guess is a list of cases (byte arrays are
/// `application/octet-stream`, primitives are `text/plain`), and reimplementing it
/// here would make this crate a second utoipa to keep in step. Anything but an
/// explicit `multipart/form-data` is a finding, and so is a form route with no
/// `request_body` at all.
fn form_body_declares_multipart(handler: &AnnotatedHandler) -> Vec<Finding> {
    let Some(binding) = handler.route_body() else {
        return Vec::new();
    };
    let BodyBinding::Form(form) = binding.body() else {
        return Vec::new();
    };
    if handler
        .annotation
        .body_content_type
        .as_ref()
        .is_some_and(|declared| declared.value == "multipart/form-data")
    {
        return Vec::new();
    }

    let declared = match &handler.annotation.request_body {
        Some(declared) => match declared.value.type_name() {
            Some(name) => format!("request_body = {name}"),
            None => "a request_body schema this tool does not read".to_owned(),
        },
        None => "no request body at all".to_owned(),
    };
    vec![Finding::at(
        &handler.file,
        handler.signature_line(),
        &handler.name,
        &format!(
            "the route binds a form (Form<{form}>), so its body is multipart/form-data, but the \
             annotation declares {declared} and names no multipart/form-data media type, which \
             utoipa documents as application/json; a generated client would send JSON to a form \
             endpoint"
        ),
    )]
}

/// B5 — every parameter the route binds is described by the annotation.
///
/// `rocket_extras` publishes a parameter for every name the route attribute
/// binds — each path segment and each `?<name>` — whether or not `params(…)`
/// mentions it, and a bound parameter's description reaches the document only
/// from `description = "…"` in its tuple. So a bound name the annotation does
/// not describe ships anyway: a generated client sees a name and a schema with
/// nothing to explain either.
///
/// The finding anchors at the declaration when one exists, because that line is
/// where the description is missing, and at the route attribute when none does.
/// Header and cookie parameters are out of scope for the reason B1 gives: no
/// route attribute spells them, so there is nothing to compare against.
fn bound_parameters_are_described(handler: &AnnotatedHandler) -> Vec<Finding> {
    let Some(route) = handler.route.as_ref() else {
        return Vec::new();
    };
    let bindings = route
        .path_segments
        .iter()
        .map(|name| (name, ParameterLocation::Path, "path"))
        .chain(
            route
                .query
                .iter()
                .map(|name| (name, ParameterLocation::Query, "query")),
        );
    bindings
        .filter_map(|(name, location, written)| {
            let declared = handler
                .annotation
                .params
                .iter()
                .find(|declared| declared.name == *name && declared.location == location);
            if declared.is_some_and(|declared| {
                declared
                    .description
                    .as_deref()
                    .is_some_and(|description| !description.trim().is_empty())
            }) {
                return None;
            }
            let line = match declared {
                Some(declared) => declared.line,
                None => route.path.as_ref()?.line,
            };
            Some(Finding::at(
                &handler.file,
                line,
                &handler.name,
                &format!(
                    "the route binds the {written} parameter \"{name}\", but the annotation's \
                     params(…) gives it no description: a bound parameter's description reaches \
                     the document only through description = \"…\""
                ),
            ))
        })
        .collect()
}

// ── Section P — response statuses ─────────────────────────────────────────────

/// `rocket::http::Status` constants and their codes.
///
/// A fact of the Rocket crate rather than of this backend — the same class of
/// external knowledge as B2's `Option` — held as one table so a `Status::…`
/// spelling in source can be read. A constant outside the table is an
/// `unreadable_status` finding rather than a guess.
fn rocket_status_code(name: &str) -> Option<u16> {
    Some(match name {
        "Ok" => 200,
        "Created" => 201,
        "Accepted" => 202,
        "NonAuthoritativeInformation" => 203,
        "NoContent" => 204,
        "PartialContent" => 206,
        "MultiStatus" => 207,
        "MovedPermanently" => 301,
        "Found" => 302,
        "SeeOther" => 303,
        "NotModified" => 304,
        "TemporaryRedirect" => 307,
        "PermanentRedirect" => 308,
        "BadRequest" => 400,
        "Unauthorized" => 401,
        "PaymentRequired" => 402,
        "Forbidden" => 403,
        "NotFound" => 404,
        "MethodNotAllowed" => 405,
        "NotAcceptable" => 406,
        "RequestTimeout" => 408,
        "Conflict" => 409,
        "Gone" => 410,
        "PayloadTooLarge" => 413,
        "UriTooLong" => 414,
        "UnsupportedMediaType" => 415,
        "ImATeapot" => 418,
        "UnprocessableEntity" => 422,
        "TooManyRequests" => 429,
        "InternalServerError" => 500,
        "NotImplemented" => 501,
        "BadGateway" => 502,
        "ServiceUnavailable" => 503,
        "GatewayTimeout" => 504,
        _ => return None,
    })
}

/// Everything section P derives from source: the app-error map, the tree's
/// fallible aliases, its guards, and the findings the derivations produced.
#[derive(Debug, Default)]
struct Derivations {
    /// `ErrorKind` variant → status code, complete over [`Self::kind_variants`].
    kind_codes: BTreeMap<String, u16>,
    /// Every status code `http_status` can return — half of P4's universe.
    error_codes: BTreeSet<u16>,
    /// The `ErrorKind` variants the map declares, for the unknown-kind finding.
    kind_variants: BTreeSet<String>,
    /// Type aliases whose right-hand side is `Result<…>` — `AppResult`.
    fallible_aliases: BTreeSet<String>,
    /// A `FromRequest` type → the literal statuses its outcome arms name.
    guard_codes: BTreeMap<String, BTreeSet<u16>>,
    /// `FromRequest` types whose outcome status is computed rather than
    /// literal. They require nothing from P2; the set is pinned by tests.
    dynamic_guards: BTreeSet<String>,
    /// Findings the derivations themselves produced (unreadable guard status).
    findings: Vec<Finding>,
}

/// Read the `ErrorKind` variants and their `http_status` mapping from a file
/// shaped like `backend/src/error.rs`.
///
/// The mapping is read rather than copied: a copy in this crate would be a
/// second place the backend's status mapping could rot — the failure mode the
/// crate's no-backend-facts boundary exists to prevent.
fn parse_app_error_map(origin: &str, source: &str) -> Result<Derivations, ScanError> {
    let fail = |message: String| ScanError {
        file: origin.to_owned(),
        message,
    };

    let mut derivations = Derivations::default();

    let enum_at = source
        .find("enum ErrorKind")
        .ok_or_else(|| fail("must declare `enum ErrorKind`, which section P reads".to_owned()))?;
    let body_open = source[enum_at..]
        .find('{')
        .map(|at| enum_at + at)
        .ok_or_else(|| fail("`enum ErrorKind` must have a body".to_owned()))?;
    let body_close = source[body_open..]
        .find('}')
        .map(|at| body_open + at)
        .ok_or_else(|| fail("`enum ErrorKind` body must close".to_owned()))?;
    let mut enum_body = blank_strings_and_comments(&source[body_open + 1..body_close]);
    blank_attributes(&mut enum_body);
    derivations.kind_variants = idents_in(&enum_body).into_iter().collect();

    let fn_at = source
        .find("fn http_status")
        .ok_or_else(|| fail("must declare `fn http_status`, which section P reads".to_owned()))?;
    let match_at = source[fn_at..]
        .find("match self.kind")
        .map(|at| fn_at + at)
        .ok_or_else(|| fail("`fn http_status` must match `self.kind`".to_owned()))?;
    let match_open = source[match_at..]
        .find('{')
        .map(|at| match_at + at)
        .ok_or_else(|| fail("`fn http_status` match must have a body".to_owned()))?;
    let match_close = source[match_open..]
        .find('}')
        .map(|at| match_open + at)
        .ok_or_else(|| fail("`fn http_status` match body must close".to_owned()))?;
    let content = blank_strings_and_comments(&source[match_open + 1..match_close]);

    // The `_` arm's status, which is what an unlisted variant falls through to.
    let default_code = match content.find("_ =>") {
        Some(at) => status_code_in(&content[at + 4..]),
        None => None,
    };

    // Named arms: `ErrorKind::X => Status::Y`.
    let mut from = 0;
    while let Some(at) = content[from..].find("ErrorKind::") {
        let kind_start = from + at + "ErrorKind::".len();
        let kind_end = ident_end(&content, kind_start);
        let kind = content[kind_start..kind_end].to_owned();
        from = kind_end;
        let Some(arrow) = content[from..].find("=>") else {
            break;
        };
        if let Some(code) = status_code_in(&content[from + arrow + 2..]) {
            derivations.kind_codes.insert(kind, code);
        }
    }

    // Every variant needs a code: its named arm, or the `_` default. A map with
    // neither cannot answer for a body that raises the variant, so it fails.
    let variants = derivations.kind_variants.clone();
    for variant in variants {
        if derivations.kind_codes.contains_key(&variant) {
            continue;
        }
        let code = default_code.ok_or_else(|| {
            fail(format!(
                "`ErrorKind::{variant}` has no arm and `http_status` has no `_` default"
            ))
        })?;
        derivations.kind_codes.insert(variant, code);
    }
    derivations.error_codes = derivations.kind_codes.values().copied().collect();
    if let Some(code) = default_code {
        derivations.error_codes.insert(code);
    }

    Ok(derivations)
}

/// The `type X = Result<…>` aliases of one parsed file — how this tool learns
/// that `AppResult<…>` is fallible without holding the name as a fact.
fn collect_aliases(parsed: &syn::File, derivations: &mut Derivations) {
    for item in &parsed.items {
        let syn::Item::Type(item_type) = item else {
            continue;
        };
        let rendered = type_text(&item_type.ty);
        let head = path_head(&rendered);
        if head == "Result" {
            derivations
                .fallible_aliases
                .insert(item_type.ident.to_string());
        }
    }
}

/// Every `FromRequest` impl of one parsed file: its literal outcome statuses,
/// or its dynamic mark, plus a finding for a `Status` constant the table does
/// not know.
fn collect_guards(parsed: &syn::File, source: &str, file: &str, derivations: &mut Derivations) {
    for item in &parsed.items {
        let syn::Item::Impl(item_impl) = item else {
            continue;
        };
        let Some((trait_path, _)) = &item_impl.trait_ else {
            continue;
        };
        if trait_path
            .segments
            .last()
            .is_none_or(|segment| segment.ident != "FromRequest")
        {
            continue;
        }
        let Some(guard) = (match item_impl.self_ty.as_ref() {
            syn::Type::Path(path) => path
                .path
                .segments
                .last()
                .map(|segment| segment.ident.to_string()),
            _ => None,
        }) else {
            continue;
        };
        let start_line = item_impl.span().start().line;
        let code =
            blank_strings_and_comments(line_slice(source, start_line, item_impl.span().end().line));
        let mut codes = BTreeSet::new();
        let mut dynamic = false;
        scan_outcomes(
            &code,
            start_line,
            file,
            &guard,
            &mut codes,
            &mut dynamic,
            &mut derivations.findings,
        );
        if !codes.is_empty() {
            derivations
                .guard_codes
                .entry(guard.clone())
                .or_default()
                .extend(codes);
        }
        if dynamic {
            derivations.dynamic_guards.insert(guard);
        }
    }
}

/// Walk one `FromRequest` impl's `Outcome::Error(…)` / `Outcome::Forward(…)`
/// sites: a literal `Status::X` arm contributes its code, anything else marks
/// the guard dynamic.
fn scan_outcomes(
    code: &str,
    start_line: usize,
    file: &str,
    guard: &str,
    codes: &mut BTreeSet<u16>,
    dynamic: &mut bool,
    findings: &mut Vec<Finding>,
) {
    for marker in ["Outcome::Error(", "Outcome::Forward("] {
        let mut from = 0;
        while let Some(at) = code[from..].find(marker) {
            let mut pos = from + at + marker.len();
            from = pos;
            // Skip whitespace and, for `Error`, the tuple's opening paren.
            let bytes = code.as_bytes();
            while pos < bytes.len() && (bytes[pos] as char).is_whitespace() {
                pos += 1;
            }
            if marker.starts_with("Outcome::Error") && pos < bytes.len() && bytes[pos] == b'(' {
                pos += 1;
                while pos < bytes.len() && (bytes[pos] as char).is_whitespace() {
                    pos += 1;
                }
            }
            if code[pos..].starts_with("Status::") {
                let name_start = pos + "Status::".len();
                let name_end = ident_end(code, name_start);
                let name = &code[name_start..name_end];
                match rocket_status_code(name) {
                    Some(code_value) => {
                        codes.insert(code_value);
                    }
                    None => {
                        let line = start_line + code[..name_start].matches('\n').count();
                        findings.push(Finding::at(
                            file,
                            line,
                            "unreadable_guard_status",
                            &format!(
                                "the outcome of {guard} reads Status::{name}, which is not a \
                                 Status constant this tool knows"
                            ),
                        ));
                    }
                }
            } else {
                *dynamic = true;
            }
        }
    }
}

/// The line a `responses(…)` finding anchors to: the `responses` keyword when
/// the annotation has one, the signature otherwise.
fn responses_line(handler: &AnnotatedHandler) -> usize {
    handler
        .annotation
        .responses
        .as_ref()
        .map_or(handler.sig_line, |responses| responses.line)
}

/// The readable declared codes, together with a finding per unreadable
/// spelling. Shared by the P rules so an unreadable entry is reported exactly
/// once — by [`declared_statuses_within_universe`].
fn declared_codes(handler: &AnnotatedHandler) -> BTreeSet<u16> {
    handler
        .annotation
        .statuses
        .iter()
        .filter_map(|status| match status.value {
            StatusValue::Code(code) => Some(code),
            StatusValue::Unreadable(_) => None,
        })
        .collect()
}

/// Is the return type fallible — a `Result` or one of the tree's aliases?
fn is_fallible(return_type: &str, derivations: &Derivations) -> bool {
    let head = path_head(return_type);
    head == "Result" || derivations.fallible_aliases.contains(head)
}

/// The head identifier of a type path written as text (`AppResult<Json<T>>`
/// gives `AppResult`, `crate::router::AppResult<T>` gives `AppResult`).
fn path_head(text: &str) -> &str {
    let head = text.split('<').next().unwrap_or(text).trim();
    head.rsplit("::").next().unwrap_or(head)
}

/// The first generic argument's text, if the type has one.
fn generic_payload(text: &str) -> Option<String> {
    let open = text.find('<')?;
    let close = text.rfind('>')?;
    (close > open).then(|| text[open + 1..close].to_owned())
}

/// The status a Rocket `Redirect` constructor produces.
///
/// An external-crate semantic, held as one table beside [`rocket_status_code`]
/// because the status is not written in this repository's source — it lives in
/// the constructor. A constructor outside the table is an `unreadable_status`
/// finding rather than a guess.
fn redirect_ctor_code(name: &str) -> Option<u16> {
    Some(match name {
        "moved" => 301,
        "found" => 302,
        "to" => 303,
        "temporary" => 307,
        "permanent" => 308,
        _ => return None,
    })
}

/// P1 — the success statuses the handler can answer, or why they cannot be
/// read.
///
/// A fallible return contributes its payload's success; `Status` is every
/// `Status::` constant its body returns; `Redirect` is every constructor its
/// body calls (`Redirect::to` is 303, not 302); anything else is 200. The
/// "anything else" is the rule's documented limit: an exotic responder that is
/// not 200 would need this match extended.
fn success_statuses(
    handler: &AnnotatedHandler,
    derivations: &Derivations,
) -> Result<BTreeSet<u16>, String> {
    let payload = if is_fallible(&handler.return_type, derivations) {
        generic_payload(&handler.return_type).unwrap_or_else(|| handler.return_type.clone())
    } else {
        handler.return_type.clone()
    };
    match path_head(&payload) {
        "Redirect" => {
            if handler.body_redirect_ctors.is_empty() {
                return Err(format!(
                    "{} returns Redirect, and its body has no Redirect:: constructor to read",
                    handler.name
                ));
            }
            let mut codes = BTreeSet::new();
            for constructor in &handler.body_redirect_ctors {
                match redirect_ctor_code(&constructor.value) {
                    Some(code) => {
                        codes.insert(code);
                    }
                    None => {
                        return Err(format!(
                            "{} returns Redirect, and Redirect::{} is not a Redirect \
                             constructor this tool knows",
                            handler.name, constructor.value
                        ));
                    }
                }
            }
            Ok(codes)
        }
        "Status" => {
            if handler.body_status_consts.is_empty() {
                return Err(format!(
                    "{} returns Status, and its body has no Status:: constant to read",
                    handler.name
                ));
            }
            let mut codes = BTreeSet::new();
            for constant in &handler.body_status_consts {
                match rocket_status_code(&constant.value) {
                    Some(code) => {
                        codes.insert(code);
                    }
                    None => {
                        return Err(format!(
                            "{} returns Status, and Status::{} is not a Status constant this \
                             tool knows",
                            handler.name, constant.value
                        ));
                    }
                }
            }
            Ok(codes)
        }
        // Anything else — a tuple responder, a stream, a shape `type_text`
        // renders as `?` — answers 200. This is the rule's documented limit:
        // Rocket's non-200 responders are `Redirect` and `Status`, both
        // handled above, and a future exotic responder extends this match.
        _ => Ok(BTreeSet::from([200])),
    }
}

/// P1 — the declared success statuses must be the handler's.
fn success_statuses_declared(
    handler: &AnnotatedHandler,
    derivations: &Derivations,
) -> Vec<Finding> {
    // With nothing declared, A2 has already reported the defect; a second
    // finding about the same absence would say it worse.
    if handler.annotation.statuses.is_empty() {
        return Vec::new();
    }
    let required = match success_statuses(handler, derivations) {
        // The unreadable success is P1's own finding; P4 skips its comparison.
        Err(message) => {
            return vec![Finding::at(
                &handler.file,
                handler.sig_line,
                "unreadable_status",
                &message,
            )];
        }
        Ok(required) => required,
    };
    let missing: Vec<u16> = required
        .difference(&declared_codes(handler))
        .copied()
        .collect();
    if missing.is_empty() {
        return Vec::new();
    }
    vec![Finding::at(
        &handler.file,
        responses_line(handler),
        "success_status",
        &format!(
            "{} can answer {}, but responses() does not declare it",
            handler.name,
            render_codes(&missing)
        ),
    )]
}

/// The identifiers of every argument type — `GuardResult<GuardAdmin>` gives
/// `GuardResult` and `GuardAdmin`, looked up in the guard table exactly.
fn guard_idents(handler: &AnnotatedHandler) -> impl Iterator<Item = &str> {
    handler
        .arguments
        .iter()
        .flat_map(|argument| {
            argument
                .ty
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .collect::<Vec<_>>()
        })
        .filter(|token| !token.is_empty())
}

/// P2 — every literal status of a guard named in the signature must be
/// declared. Dynamic guards require nothing; see [`Derivations::dynamic_guards`].
fn guard_statuses_declared(handler: &AnnotatedHandler, derivations: &Derivations) -> Vec<Finding> {
    if handler.annotation.statuses.is_empty() {
        return Vec::new();
    }
    let declared = declared_codes(handler);
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    for ident in guard_idents(handler) {
        let Some(codes) = derivations.guard_codes.get(ident) else {
            continue;
        };
        if !seen.insert(ident) {
            continue;
        }
        let missing: Vec<u16> = codes.difference(&declared).copied().collect();
        if missing.is_empty() {
            continue;
        }
        findings.push(Finding::at(
            &handler.file,
            responses_line(handler),
            "guard_status",
            &format!(
                "{ident} can answer {}, but responses() does not declare it",
                render_codes(&missing)
            ),
        ));
    }
    findings
}

/// P3 — every `ErrorKind::` literal in the body must map to a declared status;
/// a kind the map does not know is a finding of its own.
fn body_kind_statuses_declared(
    handler: &AnnotatedHandler,
    derivations: &Derivations,
) -> Vec<Finding> {
    if handler.annotation.statuses.is_empty() {
        return Vec::new();
    }
    let declared = declared_codes(handler);
    let mut findings = Vec::new();
    let mut seen = BTreeSet::new();
    // One finding per missing code: several kinds can map to 500, and the fix
    // is a single response entry either way.
    let mut reported_codes = BTreeSet::new();
    for kind in &handler.body_error_kinds {
        if !seen.insert(kind.value.clone()) {
            continue;
        }
        let Some(code) = derivations.kind_codes.get(&kind.value) else {
            findings.push(Finding::at(
                &handler.file,
                kind.line,
                "unknown_error_kind",
                &format!(
                    "{} raises ErrorKind::{}, which is not a variant of the ErrorKind enum in \
                     the app-error map",
                    handler.name, kind.value
                ),
            ));
            continue;
        };
        if declared.contains(code) || !reported_codes.insert(*code) {
            continue;
        }
        findings.push(Finding::at(
            &handler.file,
            responses_line(handler),
            "body_kind_status",
            &format!(
                "{} raises ErrorKind::{}, which answers {code}, but responses() does not \
                 declare it",
                handler.name, kind.value
            ),
        ));
    }
    findings
}

/// P4 — every readable declared code must lie in the handler's universe.
///
/// The universe over-approximates on purpose: success, guards, body kinds, the
/// whole `http_status` range when the handler is fallible, and 400 when the
/// route binds a body or query Rocket can reject before the handler runs. That
/// is what keeps this direction free of false positives — helper-raised codes
/// stay inside it — while a success code the handler never returns, or an error
/// code on a bindingless infallible route, still flags.
fn declared_statuses_within_universe(
    handler: &AnnotatedHandler,
    derivations: &Derivations,
) -> Vec<Finding> {
    let mut findings = Vec::new();
    let mut declared_at: BTreeMap<u16, usize> = BTreeMap::new();
    for status in &handler.annotation.statuses {
        match &status.value {
            StatusValue::Code(code) => {
                declared_at.entry(*code).or_insert(status.line);
            }
            StatusValue::Unreadable(text) => {
                findings.push(Finding::at(
                    &handler.file,
                    status.line,
                    "unreadable_status",
                    &format!(
                        "responses() declares `{text}`, which is not a status code this tool \
                         can read"
                    ),
                ));
            }
        }
    }

    let success = match success_statuses(handler, derivations) {
        Err(_) => return findings,
        Ok(success) => success,
    };
    let mut universe = success;
    for ident in guard_idents(handler) {
        if let Some(codes) = derivations.guard_codes.get(ident) {
            universe.extend(codes.iter().copied());
        }
    }
    for kind in &handler.body_error_kinds {
        if let Some(code) = derivations.kind_codes.get(&kind.value) {
            universe.insert(*code);
        }
    }
    if is_fallible(&handler.return_type, derivations) {
        universe.extend(derivations.error_codes.iter().copied());
    }
    let route_binds_early_400 = handler
        .route
        .as_ref()
        .is_some_and(|route| route.data.is_some() || !route.query.is_empty());
    if route_binds_early_400 {
        universe.insert(400);
    }
    // Rocket's data guards (Json<T> bodies, path/query param extraction) reject
    // malformed input with 422 before the handler runs, so any route that reads
    // dynamic input can answer it. Documented per the spec-reconciliation
    // triage; see docs/briefs/rocket-guards.md.
    let route_binds_early_422 = handler.route.as_ref().is_some_and(|route| {
        route.data.is_some() || !route.query.is_empty() || !route.path_segments.is_empty()
    });
    if route_binds_early_422 {
        universe.insert(422);
    }

    for (code, line) in declared_at {
        if universe.contains(&code) {
            continue;
        }
        findings.push(Finding::at(
            &handler.file,
            line,
            "declared_status",
            &format!("responses() declares {code}, but nothing this handler can answer is {code}"),
        ));
    }
    findings
}

/// Sorted codes for a finding message: `405` or `405, 500`.
fn render_codes(codes: &[u16]) -> String {
    codes
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The `lines` region of `source` (1-based, inclusive).
fn line_slice(source: &str, from_line: usize, to_line: usize) -> &str {
    let start: usize = source
        .split_inclusive('\n')
        .take(from_line.saturating_sub(1))
        .map(str::len)
        .sum();
    let span: usize = source[start.min(source.len())..]
        .split_inclusive('\n')
        .take(to_line.saturating_sub(from_line) + 1)
        .map(str::len)
        .sum();
    &source[start.min(source.len())..(start + span).min(source.len())]
}

/// Blank out line comments, block comments and string literals byte for byte,
/// preserving newlines, so a pattern scan sees only code and every position
/// still maps to the original source.
///
/// A raw string containing quotes can blank past its end; the consequence is a
/// missed signal (under-approximation), never a fabricated one.
fn blank_strings_and_comments(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'/' => {
                while i < bytes.len() && bytes[i] != b'\n' {
                    out[i] = b' ';
                    i += 1;
                }
            }
            b'/' if i + 1 < bytes.len() && bytes[i + 1] == b'*' => {
                let start = i;
                i += 2;
                while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                    i += 1;
                }
                i = (i + 2).min(bytes.len());
                for byte in &mut out[start..i] {
                    if *byte != b'\n' {
                        *byte = b' ';
                    }
                }
            }
            b'"' => {
                let start = i;
                i += 1;
                while i < bytes.len() && bytes[i] != b'"' {
                    if bytes[i] == b'\\' {
                        i += 1;
                    }
                    i += 1;
                }
                if i < bytes.len() {
                    i += 1;
                }
                for byte in &mut out[start..i] {
                    if *byte != b'\n' {
                        *byte = b' ';
                    }
                }
            }
            _ => i += 1,
        }
    }
    String::from_utf8(out).expect("blanking only writes ASCII spaces")
}

/// Blank every `#[…]` group in place, for reading an enum body without its
/// attribute macros.
fn blank_attributes(text: &mut String) {
    let bytes = text.as_bytes();
    let mut out = bytes.to_vec();
    let mut i = 0;
    while i + 1 < bytes.len() {
        if bytes[i] == b'#' && bytes[i + 1] == b'[' {
            let start = i;
            let mut depth = 0;
            while i < bytes.len() {
                match bytes[i] {
                    b'[' => depth += 1,
                    b']' => {
                        depth -= 1;
                        if depth == 0 {
                            i += 1;
                            break;
                        }
                    }
                    _ => {}
                }
                i += 1;
            }
            for byte in &mut out[start..i.min(bytes.len())] {
                *byte = b' ';
            }
        } else {
            i += 1;
        }
    }
    *text = String::from_utf8(out).expect("blanking only writes ASCII spaces");
}

/// Every identifier-like run in `text`.
fn idents_in(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|part| !part.is_empty())
        .map(ToOwned::to_owned)
        .collect()
}

/// The end of the identifier starting at `start`.
fn ident_end(text: &str, start: usize) -> usize {
    let rest = &text[start.min(text.len())..];
    start
        + rest
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .unwrap_or(rest.len())
}

/// The status code of the first `Status::X` in `text`.
fn status_code_in(text: &str) -> Option<u16> {
    let at = text.find("Status::")?;
    let start = at + "Status::".len();
    let end = ident_end(text, start);
    rocket_status_code(&text[start..end])
}

/// Every annotation rule over one source file: sections A, B and P.
///
/// `app_error_map` is the source of the `ErrorKind` → `http_status` mapping P3
/// reads, shaped like `backend/src/error.rs`.
pub fn findings_in_source(
    name: &str,
    source: &str,
    app_error_map: &str,
) -> Result<Vec<Finding>, ScanError> {
    let parsed: syn::File = syn::parse_file(source).map_err(|error| ScanError {
        file: name.to_owned(),
        message: format!("must parse as Rust: {error}"),
    })?;
    let mut derivations = parse_app_error_map("app_error_map", app_error_map)?;
    collect_aliases(&parsed, &mut derivations);
    collect_guards(&parsed, source, name, &mut derivations);
    let mut findings = std::mem::take(&mut derivations.findings);
    for handler in annotated_handlers(name, source, &parsed) {
        findings.extend(rules_over(&handler, &derivations));
    }
    Ok(findings)
}

/// Read every `.rs` file under `source_root`, recursively, as `(name, source)`
/// pairs sorted by name so a scan of the same tree is reproducible.
fn rust_sources(source_root: &Path) -> Result<Vec<(String, String)>, ScanError> {
    fn walk(
        directory: &Path,
        source_root: &Path,
        sources: &mut Vec<(String, String)>,
    ) -> Result<(), ScanError> {
        let entries = std::fs::read_dir(directory).map_err(|error| ScanError {
            file: relative_name(directory, source_root),
            message: format!("must be readable: {error}"),
        })?;
        for entry in entries {
            let entry = entry.map_err(|error| ScanError {
                file: relative_name(directory, source_root),
                message: format!("must be readable: {error}"),
            })?;
            let path = entry.path();
            if path.is_dir() {
                walk(&path, source_root, sources)?;
            } else if path.extension().is_some_and(|extension| extension == "rs") {
                let name = relative_name(&path, source_root);
                let source = std::fs::read_to_string(&path).map_err(|error| ScanError {
                    file: name.clone(),
                    message: format!("must be readable: {error}"),
                })?;
                sources.push((name, source));
            }
        }
        Ok(())
    }

    let mut sources = Vec::new();
    walk(source_root, source_root, &mut sources)?;
    sources.sort();
    Ok(sources)
}

/// Every rule over every `.rs` file under `source_root`.
///
/// The findings, the file count and one [`HandlerSummary`] per annotated handler
/// all come from the same walk, so a caller can assert on coverage as well as on
/// findings without walking the tree a second time.
pub fn scan_source_root(source_root: &Path, app_error_map: &Path) -> Result<TreeReport, ScanError> {
    let sources = rust_sources(source_root)?;
    let map_name = app_error_map.to_string_lossy().into_owned();
    let map_source = std::fs::read_to_string(app_error_map).map_err(|error| ScanError {
        file: map_name.clone(),
        message: format!("must be readable: {error}"),
    })?;
    let mut derivations = parse_app_error_map(&map_name, &map_source)?;

    // Pass one: the tree-wide derivations — fallible aliases and guards live in
    // different files from the handlers that use them, so they are collected
    // before any rule runs.
    let mut parsed_files = Vec::new();
    for (name, source) in &sources {
        let parsed: syn::File = syn::parse_file(source).map_err(|error| ScanError {
            file: name.clone(),
            message: format!("must parse as Rust: {error}"),
        })?;
        collect_aliases(&parsed, &mut derivations);
        collect_guards(&parsed, source, name, &mut derivations);
        parsed_files.push((name, source, parsed));
    }

    let mut report = TreeReport {
        source_root: source_root.to_owned(),
        files_scanned: sources.len(),
        handlers: Vec::new(),
        findings: std::mem::take(&mut derivations.findings),
        dynamic_guards: derivations.dynamic_guards.iter().cloned().collect(),
        resolved_guards: derivations.guard_codes.keys().cloned().collect(),
    };

    // Pass two: every rule over every annotated handler.
    for (name, source, parsed) in &parsed_files {
        for handler in annotated_handlers(name, source, parsed) {
            report.findings.extend(rules_over(&handler, &derivations));
            report.handlers.push(HandlerSummary {
                file: handler.file.clone(),
                name: handler.name.clone(),
                verb: handler.route.as_ref().and_then(|route| route.verb.clone()),
                path: handler
                    .route
                    .as_ref()
                    .and_then(|route| route.path.as_ref().map(|path| path.value.clone())),
                tag: handler.annotation.tags.first().map(|tag| tag.value.clone()),
                arguments: handler
                    .arguments
                    .iter()
                    .map(|argument| (argument.ident.clone(), argument.is_optional()))
                    .collect(),
                declared_parameters: handler.annotation.params.len(),
                unread_parameters: handler.annotation.unread_params,
                request_bodies: usize::from(handler.annotation.request_body.is_some()),
                bodies_compared: usize::from(comparable_body(&handler).is_some()),
            });
        }
    }

    Ok(report)
}
