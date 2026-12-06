# Layout and conventions

[ARCHITECTURE.md](../ARCHITECTURE.md) has the theory: what foac is, the module
map, the key decisions and the rules they impose, and where the system is
meant to grow. Read it first; this file keeps the mechanics it doesn't cover.

- `src/main.rs` parses the top-level CLI and dispatches. The modules live in a
  library target (`src/lib.rs`) so that `tests/cli.rs` (end-to-end runs of the
  compiled binary) and doc tests can link against the crate; unit tests stay
  inline in each module's `#[cfg(test)]` block.
- Linear queries live in `assets/graphql/linear/queries.graphql`, and
  `graphql_client` generates their Rust types at compile time against the
  vendored `assets/graphql/linear/schema.graphql` (46k lines; grep it, don't
  read it whole): Linear's published SDK schema plus one patch, see
  [Refreshing the Linear schema](#refreshing-the-linear-schema).
- Table-mode details of the shared printer (`src/output.rs`; the reader's
  view is in [output.md](output.md)): the table is sized to the terminal
  width; list columns and `get` rows sort by `Tier` (lead ID, handle, core,
  plain, timestamp, ID, URL, opaque; `HANDLE_KEYS` and `CORE_KEYS` are the
  ranked name lists), `spread_fields` lifts a record's data out of its
  envelope (Jira and Airtable `fields`, a Notion page's `properties`), a
  nested record renders through `summary` as the field that names it or,
  for Notion's typed values, the value its `type` points at, list cells are
  clipped (`console::truncate_str`) and `get` text is wrapped (`textwrap`)
  before `tabled` draws; enable and disable print the same keyed map as
  `provider list` with the changed provider's values bolded; single-provider
  auth status and login print a two-line summary (logout one line) while JSON
  stays a one-key map; the all-provider auth table flattens `account` to an
  identity string and a provider's JSON error body to its message. Version,
  update, and skill output bypass the printer.
- Failures print in one place too: `main.rs` hands the error to
  `output::print_error`, which leaves it untouched in JSON mode and, in
  table mode, puts an `error:` headline (`error_headline`, a heuristic over
  the providers' error shapes) above it. Commands return errors; they do not
  print them.
- For Linear, `list` filter flags accept a UUID or a human name (see
  `eq_filter`), while `create`/`update` flags require UUIDs. `--team` on
  `issue list` and `project list` goes through `exact_team_filter` instead:
  on the root `issues` and `projects` queries Linear expands a team id to
  the team's sub-teams, while a key matches the team alone, so a UUID also
  carries `ancestors: { every: { id: { neq } } }` to select the same rows as
  the key. No test can exercise that Linear behavior; the live comparison in
  issue #167 does.
- Linear has no move mutation for sub-issues: a sub-issue's place is its
  `subIssueSortOrder` float. `issue create|update --before/--after ISSUE`
  reads the anchor's parent's children (`SubIssueSiblings`, up to 250) and
  sends the midpoint between the anchor and its neighbor on that side, or
  one step past the anchor at either end. `children` come back in creation
  order, so `issue get` sorts them by `subIssueSortOrder` before printing.
- Linear uploads take two requests: the `fileUpload` mutation reserves a
  signed slot (`uploadUrl` plus required `headers`), then the bytes are PUT
  there with `Content-Type` and `Cache-Control`. foac drops the spent
  `uploadUrl` and `headers` from the printed data, since they would let
  anyone holding them overwrite the file until they expire. Files are served
  from `uploads.linear.app` and need the API key even when the API hands out
  a `?signature=` URL; `file download` refuses any other host so the key
  never leaves Linear.
- Every provider verb carries
  `#[command(after_long_help = outdoc::...)]`, rendering an Output section in
  `--help` (`-h` stays compact) from the shape-family templates in
  `src/outdoc.rs`: Linear connections and mutation payloads, the REST
  `{items, pageInfo}` wrapper with a per-provider `Pagination` const, raw
  objects, empty-body successes, and the Slack `ok` envelope.
  `every_provider_command_documents_its_output` in `src/main.rs` walks the
  clap tree and fails any JSON-emitting leaf without a contract.
- REST providers build on `src/rest.rs`: the shared `Api`/`send` (bearer or
  Basic auth, static provider headers, optional trailing slash), the
  `{items, pageInfo}` wrapper, `offset_page_info` (a reported total, then
  `is_last`, then a full-page heuristic — Jira and Confluence both use it),
  payload helpers, and the auth-identity HTTP. Each provider keeps its own
  remaining pagination parsing and list shapes, and prints lists through a
  provider-local `print_list`.
- GitHub uses its versioned REST API; list responses derive `pageInfo` from
  the Link header. Sentry follows the same REST pattern with cursor pagination
  from its Link header; its base URL comes from `SENTRY_URL` (default
  instance only), then the host saved with the instance's credentials by
  `foac auth sentry login` (its prompt or `--host`; default
  `https://sentry.io`), and every request path needs a trailing slash.
- Neon uses REST API v2 with a bearer API key against
  `https://console.neon.tech`. Paginated lists (`projects`, `branches`,
  `operations`) read the next cursor from the response body's
  `pagination.cursor`; Neon returns that cursor even on the last page, so
  `hasNextPage` uses a full-page heuristic instead.
- Axiom uses bearer-authenticated REST against `https://api.axiom.co`
  (`AXIOM_URL` for the default instance, then the host stored at login):
  management
  resources on `/v2`, APL queries and ingest on the `/v1` dataset endpoints
  (`POST /v1/datasets/_apl?format=tabular`,
  `POST /v1/datasets/{name}/ingest`). Personal access tokens need
  `X-Axiom-Org-Id` (`--org-id`, `AXIOM_ORG_ID` for the default instance, or
  the ID stored beside the token at login), sent as an `Api::headers`
  entry. Management lists are bare arrays with no
  pagination. Query results are transposed from Axiom's column-major
  tables into `{items, pageInfo, status}` rows; paging uses the
  `minCursor`/`maxCursor` Axiom reports in `status`.
- Firecrawl uses REST API v2 with a bearer API key; its base URL comes from
  `FIRECRAWL_API_URL` (default instance only), then the host saved with the
  instance's credentials by `foac auth firecrawl login` (its prompt or
  `--host`; default `https://api.firecrawl.dev`, an explicit `http://` is
  kept for local deployments). Sentry and Firecrawl share the hosted login
  path in `auth.rs` (`Provider::hosted`). `scrape`, `map`, and `search` are
  synchronous POSTs; `crawl`, `batch/scrape`, and `agent` are jobs created
  by POST and read by GET on their ID, so `create --wait` polls (one page per
  poll) until the status is terminal, then fetches the full status.
  Nothing paginates with cursors: `map`, `search`, and `crawl list` print
  single-page lists, and a job status carries a `next` URL whose `skip`
  value feeds `get --skip`.
- Fireflies is GraphQL like Linear: operations in
  `assets/graphql/fireflies/queries.graphql` are checked at compile time
  against the vendored `schema.graphql`. Fireflies publishes no schema file,
  and its introspection needs an API key, so refresh the schema with
  `npx get-graphql-schema https://api.fireflies.ai/graphql -h "Authorization=Bearer $FIREFLIES_API_KEY" > assets/graphql/fireflies/schema.graphql`;
  the live schema wins over docs.fireflies.ai where they disagree (`scope`
  is a plain `String`). Auth is a bearer API key. Every failure, including a
  bad key (HTTP 500, code `auth_failed`), arrives as GraphQL `errors`, so
  error codes decide, not the HTTP status. Lists are bare arrays; foac wraps
  them in `{items, pageInfo}`, with `limit`/`skip` exposed as `--limit`/`--start-at`
  and a full-page heuristic for `hasNextPage`. Plan-gated fields
  (`audio_url`, `video_url`, `analytics`) are never selected: one gated field
  fails the whole query on a Free plan.
- Notion uses bearer-authenticated REST against `https://api.notion.com/v1`
  with `Notion-Version: 2026-12-01` sent as an `Api::headers` entry. That
  version splits databases into data sources (rows are queried through
  `/v1/data_sources/{id}/query`; search filters on `page` or `data_source`),
  only accepts `in_trash`, and only takes Notion-flavored (`v2`) Markdown,
  so foac never sends `markdown_version`. Search and data source query
  return page rows with only their title property unless the request names
  more in `filter_properties`, which goes in the query string (repeated,
  one key per name) even on those POSTs: `--property`. Page bodies use
  Notion's own Markdown endpoints (`markdown` on create,
  `GET`/`PATCH /v1/pages/{id}/markdown`),
  so foac has no block converter; `page update` with both properties and a
  body sends two requests and prints the Markdown response. Lists are
  `{results, has_more, next_cursor}`, paged with `page_size`/`start_cursor`
  in the query string for GETs and in the JSON body for POSTs (search,
  data source query).
- Airtable uses bearer-authenticated REST (personal access tokens) against
  `https://api.airtable.com/v0`. Records live at `/v0/{base}/{table}` and
  comments under each record; base and table metadata at `/v0/meta/bases`.
  `record list` uses `POST /v0/{base}/{table}/listRecords`, which takes the
  GET options as a JSON body (no 16k-character URL limit, no
  `sort[0][field]` query encoding). Lists are `{<key>: [...], offset}`, the
  `offset` present only while more pages exist; `table list` (the base
  schema) is one page. Auth validates against `/v0/meta/whoami`.
- Vercel uses bearer-authenticated REST endpoints against
  `https://api.vercel.com`; API versions vary by endpoint. Team-owned
  resources add `teamId`, and list responses use `pagination.next` as the
  `until` cursor (project lists call the same cursor `from`).
- Jira uses REST API v2 (plain-text bodies; v3 requires Atlassian Document
  Format) plus the Agile 1.0 API for sprints, authenticated with HTTP Basic
  (email + API token) against the tenant host. Issue search paginates with
  `nextPageToken`; other lists use `startAt`/`maxResults`. Attachments
  upload as one multipart POST to `/issue/{key}/attachments` (field `file`,
  repeated per file) with `X-Atlassian-Token: no-check`, which Jira requires
  to accept the upload; `attachment list` reads the issue's `attachment`
  field; `attachment download` GETs `/attachment/content/{id}`, which
  redirects to Atlassian's media store.
- Jira and Confluence share the Atlassian vendor, and `src/atlassian.rs`
  holds everything that is the vendor's rather than either provider's: the
  host/email/API-token triple stored under vendor-level `atlassian_*` keys,
  its resolution (`atlassian_credentials`, `resolve_atlassian`), the
  `foac auth jira|confluence` login flow, host normalization, and the
  Basic-auth `Api` both providers request through. Each provider keeps its
  own command tree and its own `auth_identity` path, since the identity
  endpoint and its email field differ between the two.
- Confluence uses REST API v2 for spaces, pages, and footer comments, and the
  v1 root for CQL search (never ported to v2). Bodies are written as wiki markup and read
  back in the storage representation; `page update` and `comment update`
  fetch the current version and re-send omitted fields, since the v2 PUT
  requires status, title, and body alongside the incremented version. v2
  lists paginate with a cursor extracted from `_links.next`; search uses
  `start`/`limit`.
- Slack uses its Web API's HTTP-200 `ok` envelope and cursor pagination.
  Ordinary commands resolve conversation and user names by paging through the
  relevant list method. Every command, search included, uses one user token
  (`xoxp-`); bot tokens are refused.
- `provider.rs` keeps editable settings in comment-preserving `config.toml`
  and credentials in pretty-printed `credentials.json` (nested provider →
  instance → fields; the unnamed login is the `default` instance), both under
  the XDG foac directory. It also reads the nearest `.foac.toml` from the
  working directory up to `/` and layers its
  `enabled_providers`/`disabled_providers` arrays (bare provider names or
  qualified `provider@instance` names) and `[defaults]` instance table over
  the global settings; `enable`/`disable` with `--local` edit that nearest
  file, creating one in the working directory when none exists. Instance
  resolution (`resolve_instance`: flag > `[defaults]` > `default`) and name
  validation live here too. Reads and
  failures are isolated per store; writes use the shared atomic replacement
  path, with credentials mode `0600` before secret bytes are written on
  Unix.

## Refreshing the Linear schema

`assets/graphql/linear/schema.graphql` is Linear's published SDK schema with
one field added. Linear stopped publishing its `[Internal]` API surface in
late 2026, yet the API still accepts `DocumentCreateInput.initiativeId`,
which `document create --initiative` needs; a test fails without it. Refresh
with the patch applied:

```sh
curl -fsSL https://raw.githubusercontent.com/linear/linear/master/packages/sdk/src/schema.graphql |
  perl -pe '$_ .= qq(  """\n  foac: [Internal] and dropped from the published schema in 2026-12, but the API still takes it (document create --initiative).\n  """\n  initiativeId: String\n) if /^input DocumentCreateInput \{$/' \
  > assets/graphql/linear/schema.graphql
```
