use crate::outdoc;
use graphql_client::GraphQLQuery;

const API_URL: &str = "https://api.linear.app/graphql";
/// Where Linear serves uploaded files; downloads send the API key only here.
const UPLOADS_HOST: &str = "uploads.linear.app";

// Linear custom scalars, mapped to plain strings/JSON since we never compute on them.
type DateTime = String;
type TimelessDate = String;
type Duration = String;
type DateTimeOrDuration = String;
type TimelessDateOrDuration = String;
#[allow(clippy::upper_case_acronyms)]
type JSONObject = serde_json::Value;

// The derive reads these files, but cargo does not track them; including
// them makes an edited schema or query rebuild instead of reusing a stale
// (and possibly no longer compiling) build.
const _: &str = include_str!("../assets/graphql/linear/schema.graphql");
const _: &str = include_str!("../assets/graphql/linear/queries.graphql");

macro_rules! linear_query {
    ($($name:ident),+ $(,)?) => {$(
        #[derive(GraphQLQuery)]
        #[graphql(
            schema_path = "assets/graphql/linear/schema.graphql",
            query_path = "assets/graphql/linear/queries.graphql",
            variables_derives = "Clone, Default",
            skip_serializing_none
        )]
        struct $name;
    )+};
}

linear_query!(
    WorkspaceGet,
    IssueList,
    IssueGet,
    IssueCreate,
    IssueUpdate,
    SubIssueSiblings,
    CommentList,
    CommentCreate,
    CommentUpdate,
    CommentDelete,
    ProjectList,
    ProjectGet,
    ProjectCreate,
    ProjectModify,
    TeamList,
    TeamGet,
    UserList,
    UserGet,
    CycleList,
    LabelList,
    LabelCreate,
    StatusList,
    StatusGet,
    DocumentList,
    DocumentGet,
    DocumentCreate,
    DocumentUpdate,
    InitiativeList,
    InitiativeGet,
    InitiativeCreate,
    InitiativeModify,
    MilestoneList,
    MilestoneGet,
    MilestoneCreate,
    MilestoneUpdate,
    ProjectLabelList,
    StatusUpdateGet,
    StatusUpdateCreate,
    StatusUpdateModify,
    StatusUpdateArchive,
    InitiativeStatusUpdateGet,
    InitiativeStatusUpdateCreate,
    InitiativeStatusUpdateModify,
    InitiativeStatusUpdateArchive,
    AttachmentGet,
    AttachmentCreate,
    AttachmentDelete,
    FileUpload,
    RelationLookup,
    RelationDelete,
);

// Outside the macro: its required IssueRelationType enum has no Default.
#[derive(GraphQLQuery)]
#[graphql(
    schema_path = "assets/graphql/linear/schema.graphql",
    query_path = "assets/graphql/linear/queries.graphql",
    variables_derives = "Clone",
    skip_serializing_none
)]
struct RelationCreate;

/// Build `<Filter> { id: {eq} }` when the value looks like a UUID, else
/// `<Filter> { <alt field>: {eq} }` — lets flags accept an ID or a human name/key.
macro_rules! eq_filter {
    ($m:ident, $f:ident, $idc:ident, $alt:ident, $v:expr) => {{
        let v: String = $v;
        if crate::rest::is_uuid(&v) {
            $m::$f {
                id: Some($m::$idc {
                    eq: Some(v),
                    ..Default::default()
                }),
                ..Default::default()
            }
        } else {
            $m::$f {
                $alt: Some($m::StringComparator {
                    eq: Some(v),
                    ..Default::default()
                }),
                ..Default::default()
            }
        }
    }};
}

#[derive(clap::Subcommand)]
pub enum Cmd {
    /// Issues
    #[command(subcommand)]
    Issue(IssueCmd),
    /// Comments on issues
    #[command(subcommand)]
    Comment(CommentCmd),
    /// Projects
    #[command(subcommand)]
    Project(ProjectCmd),
    /// Teams
    #[command(subcommand)]
    Team(TeamCmd),
    /// Users
    #[command(subcommand)]
    User(UserCmd),
    /// Workspace (organization) info
    #[command(subcommand)]
    Workspace(WorkspaceCmd),
    /// Cycles (sprints)
    #[command(subcommand)]
    Cycle(CycleCmd),
    /// Issue labels
    #[command(subcommand)]
    Label(LabelCmd),
    /// Workflow states (issue statuses)
    #[command(subcommand)]
    Status(StatusCmd),
    /// Documents
    #[command(subcommand)]
    Document(DocumentCmd),
    /// Initiatives
    #[command(subcommand)]
    Initiative(InitiativeCmd),
    /// Project milestones
    #[command(subcommand)]
    Milestone(MilestoneCmd),
    /// Project labels
    #[command(subcommand)]
    ProjectLabel(ProjectLabelCmd),
    /// Status updates on projects or initiatives
    #[command(subcommand)]
    StatusUpdate(StatusUpdateCmd),
    /// Issue attachments (links or uploaded files)
    #[command(subcommand)]
    Attachment(AttachmentCmd),
    /// Files in Linear's storage: upload to embed in Markdown, or download
    #[command(subcommand)]
    File(FileCmd),
    /// Issue relations (blocks, duplicate, related, similar)
    #[command(subcommand)]
    Relation(RelationCmd),
}

#[derive(clap::Args)]
pub struct Page {
    /// Max results to return
    #[arg(long, default_value_t = 50)]
    limit: i64,
    /// Cursor from a previous page's pageInfo.endCursor
    #[arg(long)]
    after: Option<String>,
}

/// Optional issue fields shared by create and update. IDs must be UUIDs
/// (look them up with `user list`, `status list`, etc.).
#[derive(clap::Args)]
pub struct IssueOpts {
    /// Markdown description
    #[arg(long)]
    description: Option<String>,
    /// Assignee user UUID
    #[arg(long)]
    assignee: Option<String>,
    /// Workflow state UUID
    #[arg(long)]
    state: Option<String>,
    /// Priority: 0 none, 1 urgent, 2 high, 3 normal, 4 low
    #[arg(long)]
    priority: Option<i64>,
    /// Parent issue UUID
    #[arg(long)]
    parent: Option<String>,
    /// Project UUID
    #[arg(long)]
    project: Option<String>,
    /// Label UUID, repeatable; on update this replaces all labels (see --remove-label)
    #[arg(long = "label")]
    labels: Option<Vec<String>>,
    /// Due date, YYYY-MM-DD
    #[arg(long)]
    due_date: Option<String>,
    /// Point estimate
    #[arg(long)]
    estimate: Option<i64>,
    /// Cycle UUID
    #[arg(long)]
    cycle: Option<String>,
    /// Place the issue just before this sibling in its parent's sub-issue
    /// list (UUID or identifier like ENG-123)
    #[arg(long, value_name = "ISSUE", conflicts_with = "after")]
    before: Option<String>,
    /// Place the issue just after this sibling in its parent's sub-issue
    /// list (UUID or identifier like ENG-123)
    #[arg(long, value_name = "ISSUE")]
    after: Option<String>,
}

#[derive(clap::Subcommand)]
pub enum IssueCmd {
    /// List issues, optionally filtered; values may be a UUID or a human name/key
    #[command(after_long_help = outdoc::linear_list("issues", &["id", "identifier"]))]
    List {
        /// Team (UUID or key like ENG)
        #[arg(long)]
        team: Option<String>,
        /// Assignee (UUID, email, or exact display name)
        #[arg(long)]
        assignee: Option<String>,
        /// Workflow state (UUID or exact name like "In Progress")
        #[arg(long)]
        state: Option<String>,
        /// Project (UUID or exact name)
        #[arg(long)]
        project: Option<String>,
        /// Label (UUID or exact name)
        #[arg(long)]
        label: Option<String>,
        /// Parent issue (UUID or identifier like ENG-123), to list its sub-issues
        #[arg(long)]
        parent: Option<String>,
        /// Full-text match on title/description
        #[arg(long)]
        query: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Get one issue by UUID or identifier like ENG-123
    #[command(after_long_help = outdoc::linear_get("issue", "issue.id (UUID); issue.identifier is the human key like ENG-123"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Create an issue
    #[command(after_long_help = outdoc::linear_mutation("issueCreate", "issue"))]
    Create {
        /// Team UUID
        #[arg(long)]
        team: String,
        #[arg(long)]
        title: String,
        #[command(flatten)]
        opts: IssueOpts,
    },
    /// Update an issue; only the flags you pass are changed
    #[command(after_long_help = outdoc::linear_mutation("issueUpdate", "issue"))]
    Update {
        /// Issue UUID or identifier like ENG-123
        id: String,
        #[arg(long)]
        title: Option<String>,
        #[command(flatten)]
        opts: IssueOpts,
        /// Label UUID to take off the issue, repeatable; other labels are kept
        #[arg(long = "remove-label", conflicts_with = "labels")]
        remove_labels: Option<Vec<String>>,
    },
}

#[derive(clap::Subcommand)]
pub enum CommentCmd {
    /// List comments on an issue
    #[command(after_long_help = outdoc::linear_nested_list("issue", "comments", &["id"]))]
    List {
        /// Issue UUID or identifier like ENG-123
        #[arg(long)]
        issue: String,
        #[command(flatten)]
        page: Page,
    },
    /// Add a comment to an issue
    #[command(after_long_help = outdoc::linear_mutation("commentCreate", "comment"))]
    Create {
        /// Issue UUID or identifier like ENG-123
        #[arg(long)]
        issue: String,
        /// Markdown body
        #[arg(long, required_unless_present = "files")]
        body: Option<String>,
        /// Local file to upload and link at the end of the body (images
        /// render inline), repeatable
        #[arg(long = "file", value_name = "PATH")]
        files: Vec<std::path::PathBuf>,
        /// Parent comment UUID, to reply in a thread
        #[arg(long)]
        parent: Option<String>,
    },
    /// Edit a comment
    #[command(after_long_help = outdoc::linear_mutation("commentUpdate", "comment"))]
    Update {
        /// Comment UUID
        id: String,
        /// Markdown body
        #[arg(long)]
        body: String,
    },
    /// Delete a comment
    #[command(after_long_help = outdoc::linear_delete("commentDelete"))]
    Delete { id: String },
}

#[derive(clap::Subcommand)]
pub enum ProjectCmd {
    /// List projects
    #[command(after_long_help = outdoc::linear_list("projects", &["id", "name"]))]
    List {
        /// Team (UUID or key)
        #[arg(long)]
        team: Option<String>,
        /// Full-text match on name/content
        #[arg(long)]
        query: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Get one project by UUID
    #[command(after_long_help = outdoc::linear_get("project", "project.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Create a project
    #[command(after_long_help = outdoc::linear_mutation("projectCreate", "project"))]
    Create {
        #[arg(long)]
        name: String,
        /// Team UUID, repeatable
        #[arg(long = "team", required = true)]
        teams: Vec<String>,
        #[arg(long)]
        description: Option<String>,
        /// Lead user UUID
        #[arg(long)]
        lead: Option<String>,
        /// Project status UUID
        #[arg(long)]
        status: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        start_date: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
    /// Update a project; only the flags you pass are changed
    #[command(after_long_help = outdoc::linear_mutation("projectUpdate", "project"))]
    Update {
        /// Project UUID
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
        /// Lead user UUID
        #[arg(long)]
        lead: Option<String>,
        /// Project status UUID
        #[arg(long)]
        status: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        start_date: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum TeamCmd {
    /// List teams
    #[command(after_long_help = outdoc::linear_list("teams", &["id", "key"]))]
    List {
        #[command(flatten)]
        page: Page,
    },
    /// Get one team by UUID or key like ENG
    #[command(after_long_help = outdoc::linear_get("team", "team.id (UUID); team.key is the human key like ENG"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
}

#[derive(clap::Subcommand)]
pub enum UserCmd {
    /// List users
    #[command(after_long_help = outdoc::linear_list("users", &["id", "name", "email"]))]
    List {
        #[command(flatten)]
        page: Page,
    },
    /// Get one user by UUID
    #[command(after_long_help = outdoc::linear_get("user", "user.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
}

#[derive(clap::Subcommand)]
pub enum WorkspaceCmd {
    /// Get the workspace and the authenticated user
    #[command(after_long_help = outdoc::lines(&[
        r#"{"organization": {...}, "viewer": {...}}"#,
        "organization is the workspace; viewer is the authenticated user",
        "Raw Linear GraphQL data; foac adds no envelope",
    ]))]
    Get,
}

#[derive(clap::Subcommand)]
pub enum CycleCmd {
    /// List cycles of a team
    #[command(after_long_help = outdoc::linear_nested_list("team", "cycles", &["id", "number"]))]
    List {
        /// Team UUID or key like ENG
        #[arg(long)]
        team: String,
        #[command(flatten)]
        page: Page,
    },
}

#[derive(clap::Subcommand)]
pub enum LabelCmd {
    /// List issue labels
    #[command(after_long_help = outdoc::linear_list("issueLabels", &["id", "name"]))]
    List {
        /// Team (UUID or key)
        #[arg(long)]
        team: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Create an issue label
    #[command(after_long_help = outdoc::linear_mutation("issueLabelCreate", "issueLabel"))]
    Create {
        #[arg(long)]
        name: String,
        /// Team UUID; omit for a workspace label
        #[arg(long)]
        team: Option<String>,
        /// Hex color like #ff0000
        #[arg(long)]
        color: Option<String>,
        #[arg(long)]
        description: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum StatusCmd {
    /// List workflow states
    #[command(after_long_help = outdoc::linear_list("workflowStates", &["id", "name"]))]
    List {
        /// Team (UUID or key)
        #[arg(long)]
        team: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Get one workflow state by UUID
    #[command(after_long_help = outdoc::linear_get("workflowState", "workflowState.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
}

#[derive(clap::Subcommand)]
pub enum DocumentCmd {
    /// List documents
    #[command(after_long_help = outdoc::linear_list("documents", &["id", "title"]))]
    List {
        /// Project (UUID or exact name)
        #[arg(long)]
        project: Option<String>,
        /// Initiative (UUID or exact name)
        #[arg(long)]
        initiative: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Get one document by UUID or slug, including its content
    #[command(after_long_help = outdoc::linear_get("document", "document.id (UUID); the URL slug also works as an id"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Create a document
    #[command(after_long_help = outdoc::linear_mutation("documentCreate", "document"))]
    Create {
        #[arg(long)]
        title: String,
        /// Markdown content
        #[arg(long)]
        content: Option<String>,
        /// Project UUID
        #[arg(long)]
        project: Option<String>,
        /// Initiative UUID
        #[arg(long)]
        initiative: Option<String>,
        /// Parent document UUID: a sub-document, in its parent's project or initiative
        #[arg(long)]
        parent: Option<String>,
    },
    /// Update a document; only the flags you pass are changed
    #[command(after_long_help = outdoc::linear_mutation("documentUpdate", "document"))]
    Update {
        /// Document UUID
        id: String,
        #[arg(long)]
        title: Option<String>,
        /// Markdown content, replaces the whole document
        #[arg(long)]
        content: Option<String>,
        /// Parent document UUID: move it under that document as a sub-document
        #[arg(long)]
        parent: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum InitiativeCmd {
    /// List initiatives
    #[command(after_long_help = outdoc::linear_list("initiatives", &["id", "name"]))]
    List {
        #[command(flatten)]
        page: Page,
    },
    /// Get one initiative by UUID
    #[command(after_long_help = outdoc::linear_get("initiative", "initiative.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Create an initiative
    #[command(after_long_help = outdoc::linear_mutation("initiativeCreate", "initiative"))]
    Create {
        #[arg(long)]
        name: String,
        #[arg(long)]
        description: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
    /// Update an initiative; only the flags you pass are changed
    #[command(after_long_help = outdoc::linear_mutation("initiativeUpdate", "initiative"))]
    Update {
        /// Initiative UUID
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum MilestoneCmd {
    /// List project milestones
    #[command(after_long_help = outdoc::linear_list("projectMilestones", &["id", "name"]))]
    List {
        /// Project (UUID or exact name)
        #[arg(long)]
        project: Option<String>,
        #[command(flatten)]
        page: Page,
    },
    /// Get one milestone by UUID
    #[command(after_long_help = outdoc::linear_get("projectMilestone", "projectMilestone.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Create a milestone
    #[command(after_long_help = outdoc::linear_mutation("projectMilestoneCreate", "projectMilestone"))]
    Create {
        /// Project UUID
        #[arg(long)]
        project: String,
        #[arg(long)]
        name: String,
        #[arg(long)]
        description: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
    /// Update a milestone; only the flags you pass are changed
    #[command(after_long_help = outdoc::linear_mutation("projectMilestoneUpdate", "projectMilestone"))]
    Update {
        /// Milestone UUID
        id: String,
        #[arg(long)]
        name: Option<String>,
        #[arg(long)]
        description: Option<String>,
        /// YYYY-MM-DD
        #[arg(long)]
        target_date: Option<String>,
    },
}

#[derive(clap::Subcommand)]
pub enum ProjectLabelCmd {
    /// List project labels
    #[command(after_long_help = outdoc::linear_list("projectLabels", &["id", "name"]))]
    List {
        #[command(flatten)]
        page: Page,
    },
}

#[derive(clap::Subcommand)]
pub enum StatusUpdateCmd {
    /// Get a status update by UUID
    #[command(after_long_help = outdoc::lines(&[
        r#"{"projectUpdate": {...}}, or {"initiativeUpdate": {...}} with --initiative"#,
        "Primary identifier: projectUpdate.id / initiativeUpdate.id (UUID)",
        "Raw Linear GraphQL data; foac adds no envelope",
    ]))]
    Get {
        id: Option<String>,
        /// The id is an initiative status update, not a project one
        #[arg(long)]
        initiative: bool,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Post a status update on a project or an initiative
    #[command(after_long_help = outdoc::lines(&[
        r#"{"projectUpdateCreate": {"success": true, "projectUpdate": {...}}}"#,
        r#"With --initiative: {"initiativeUpdateCreate": {"success": true, "initiativeUpdate": {...}}}"#,
        "Primary identifier: projectUpdateCreate.projectUpdate.id",
        "Raw Linear GraphQL data; foac adds no envelope",
    ]))]
    Create {
        /// Project UUID
        #[arg(
            long,
            conflicts_with = "initiative",
            required_unless_present = "initiative"
        )]
        project: Option<String>,
        /// Initiative UUID
        #[arg(long)]
        initiative: Option<String>,
        /// Markdown body
        #[arg(long)]
        body: String,
        /// onTrack, atRisk, or offTrack
        #[arg(long)]
        health: Option<String>,
    },
    /// Edit a status update
    #[command(after_long_help = outdoc::lines(&[
        r#"{"projectUpdateUpdate": {"success": true, "projectUpdate": {...}}}"#,
        r#"With --initiative: {"initiativeUpdateUpdate": {"success": true, "initiativeUpdate": {...}}}"#,
        "Primary identifier: projectUpdateUpdate.projectUpdate.id",
        "Raw Linear GraphQL data; foac adds no envelope",
    ]))]
    Update {
        /// Status update UUID
        id: String,
        /// The id is an initiative status update, not a project one
        #[arg(long)]
        initiative: bool,
        /// Markdown body
        #[arg(long)]
        body: Option<String>,
        /// onTrack, atRisk, or offTrack
        #[arg(long)]
        health: Option<String>,
    },
    /// Archive (delete) a status update
    #[command(after_long_help = outdoc::lines(&[
        r#"{"projectUpdateArchive": {"success": true}}, or initiativeUpdateArchive with --initiative"#,
        "Raw Linear GraphQL data; foac adds no envelope",
    ]))]
    Delete {
        /// Status update UUID
        id: String,
        /// The id is an initiative status update, not a project one
        #[arg(long)]
        initiative: bool,
    },
}

#[derive(clap::Subcommand)]
pub enum AttachmentCmd {
    /// Get one attachment by UUID
    #[command(after_long_help = outdoc::linear_get("attachment", "attachment.id (UUID)"))]
    Get {
        id: Option<String>,
        #[command(flatten)]
        from: crate::pipe::FromFlag,
    },
    /// Attach a URL, or upload and attach a local file, to an issue
    #[command(after_long_help = outdoc::linear_mutation("attachmentCreate", "attachment"))]
    Create {
        /// Issue UUID or identifier like ENG-123
        #[arg(long)]
        issue: String,
        /// URL to attach
        #[arg(long, required_unless_present = "file", conflicts_with = "file")]
        url: Option<String>,
        /// Local file to upload and attach
        #[arg(long, value_name = "PATH")]
        file: Option<std::path::PathBuf>,
        /// Defaults to the file name with --file
        #[arg(long, required_unless_present = "file")]
        title: Option<String>,
        #[arg(long)]
        subtitle: Option<String>,
    },
    /// Delete an attachment
    #[command(after_long_help = outdoc::linear_delete("attachmentDelete"))]
    Delete { id: String },
}

#[derive(clap::Subcommand)]
pub enum FileCmd {
    /// Upload a local file; put the returned assetUrl in a Markdown body
    #[command(after_long_help = outdoc::lines(&[
        r#"{"fileUpload": {"success": true, "uploadFile": {"assetUrl": "https://uploads.linear.app/...", "filename": "...", "contentType": "...", "size": 1234}}}"#,
        "Primary identifier: fileUpload.uploadFile.assetUrl; embed it as ![name](assetUrl) for images, [name](assetUrl) otherwise",
        "Raw Linear GraphQL data, minus the spent uploadUrl and headers foac already used",
    ]))]
    Upload {
        /// Local file to upload
        path: std::path::PathBuf,
    },
    /// Download a Linear-hosted file (https://uploads.linear.app/...)
    ///
    /// Use it for images and files linked in issue descriptions and comments,
    /// and for the url of an attachment created with --file.
    #[command(after_long_help = outdoc::download())]
    Download {
        /// File URL on uploads.linear.app
        url: String,
        #[command(flatten)]
        output: crate::file::OutputPath,
    },
}

#[derive(clap::Subcommand)]
pub enum RelationCmd {
    /// Relate two issues; reads as "<issue> <type> <related>", so
    /// `--issue ENG-1 --type blocks --related ENG-2` makes ENG-1 block ENG-2
    #[command(after_long_help = outdoc::linear_mutation("issueRelationCreate", "issueRelation"))]
    Create {
        /// Issue UUID or identifier like ENG-123
        #[arg(long)]
        issue: String,
        /// blocks, duplicate, related, or similar
        #[arg(long = "type", value_name = "TYPE", value_parser = ["blocks", "duplicate", "related", "similar"])]
        kind: String,
        /// Related issue UUID or identifier like ENG-123
        #[arg(long)]
        related: String,
    },
    /// Delete a relation, named the same way as on create
    /// (`--issue ENG-1 --type blocks --related ENG-2`) or by its UUID
    /// (from `issue get`: relations or inverseRelations)
    #[command(after_long_help = outdoc::linear_delete("issueRelationDelete"))]
    Delete {
        /// Relation UUID
        #[arg(
            required_unless_present = "issue",
            conflicts_with_all = ["issue", "kind", "related"]
        )]
        id: Option<String>,
        /// Issue UUID or identifier like ENG-123
        #[arg(long, requires_all = ["kind", "related"])]
        issue: Option<String>,
        /// blocks, duplicate, related, or similar
        #[arg(long = "type", value_name = "TYPE", requires = "issue", value_parser = ["blocks", "duplicate", "related", "similar"])]
        kind: Option<String>,
        /// Related issue UUID or identifier like ENG-123
        #[arg(long, requires = "issue")]
        related: Option<String>,
    },
}

/// Whether an issue node (`id` plus `identifier`) is the issue a flag named
/// by UUID or by identifier like ENG-123 (case-insensitive).
fn names_issue(node: &serde_json::Value, wanted: &str) -> bool {
    node["id"].as_str() == Some(wanted)
        || node["identifier"]
            .as_str()
            .is_some_and(|i| i.eq_ignore_ascii_case(wanted))
}

/// Linear returns `children` in creation order; put `issue get`'s sub-issues
/// in the order Linear shows them, by `subIssueSortOrder`.
fn sort_children(data: &mut serde_json::Value) {
    if let Some(nodes) = data["issue"]["children"]["nodes"].as_array_mut() {
        nodes.sort_by(|a, b| {
            let order = |n: &serde_json::Value| n["subIssueSortOrder"].as_f64().unwrap_or(f64::MAX);
            order(a).total_cmp(&order(b))
        });
    }
}

/// `subIssueSortOrder` for `issue create|update --before/--after`: looks up
/// the anchor's sub-issue list, then computes the position. `None` when
/// neither flag is set, so the field stays untouched.
fn place_sub_issue(
    instance: &str,
    issue: Option<&str>,
    parent: Option<&str>,
    opts: &IssueOpts,
) -> Result<Option<f64>, Box<dyn std::error::Error>> {
    let (anchor, after) = match (&opts.before, &opts.after) {
        (Some(anchor), _) => (anchor, false),
        (None, Some(anchor)) => (anchor, true),
        (None, None) => return Ok(None),
    };
    let data = exec::<SubIssueSiblings>(
        instance,
        sub_issue_siblings::Variables { id: anchor.clone() },
    )?;
    sub_issue_position(&data, issue, parent, anchor, after).map(Some)
}

/// The `subIssueSortOrder` that puts `issue` (`None` on create) just before
/// or after `anchor`, from a `SubIssueSiblings` response for `anchor`: the
/// midpoint between the anchor and its neighbor on that side, or one step
/// past the anchor at either end of the list. The issue must already be in
/// the list unless `parent` (the `--parent` flag) names the anchor's parent.
fn sub_issue_position(
    data: &serde_json::Value,
    issue: Option<&str>,
    parent: Option<&str>,
    anchor: &str,
    after: bool,
) -> Result<f64, Box<dyn std::error::Error>> {
    let flag = if after { "--after" } else { "--before" };
    let list_parent = &data["issue"]["parent"];
    if list_parent.is_null() {
        return Err(format!("{anchor} has no parent, so it is not in a sub-issue list").into());
    }
    let parent_key = list_parent["identifier"].as_str().unwrap_or_default();
    let children = &list_parent["children"];
    if children["pageInfo"]["hasNextPage"] == true {
        return Err(format!(
            "{parent_key} has more than 250 sub-issues; {flag} cannot see the whole list"
        )
        .into());
    }
    let nodes = children["nodes"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if let Some(issue) = issue
        && names_issue(&data["issue"], issue)
    {
        return Err(format!("{flag} names {issue} itself; pass one of its siblings").into());
    }
    match parent {
        Some(parent) if !names_issue(list_parent, parent) => {
            return Err(format!(
                "{anchor} is a sub-issue of {parent_key}, not of --parent {parent}"
            )
            .into());
        }
        Some(_) => {}
        None => match issue {
            None => {
                return Err(format!(
                    "{flag} {anchor} on create needs --parent {parent_key}, {anchor}'s parent"
                )
                .into());
            }
            Some(issue) if !nodes.iter().any(|n| names_issue(n, issue)) => {
                return Err(format!(
                    "{issue} is not a sub-issue of {parent_key}; \
                     add --parent {parent_key} to move it next to {anchor}"
                )
                .into());
            }
            Some(_) => {}
        },
    }
    // The issue's own position is about to change, so it is no neighbor.
    let mut siblings: Vec<f64> = nodes
        .iter()
        .filter(|n| !issue.is_some_and(|i| names_issue(n, i)))
        .filter_map(|n| n["subIssueSortOrder"].as_f64())
        .collect();
    siblings.sort_by(f64::total_cmp);
    let at = nodes
        .iter()
        .find(|n| n["id"] == data["issue"]["id"])
        .and_then(|n| n["subIssueSortOrder"].as_f64())
        .ok_or_else(|| format!("{anchor} has no subIssueSortOrder to place next to"))?;
    let i = siblings.partition_point(|&o| o < at);
    let neighbor = if after {
        siblings[i..].iter().find(|&&o| o > at)
    } else {
        siblings[..i].last()
    };
    let position = match neighbor {
        Some(&n) => (at + n) / 2.0,
        None if after => at + 1.0,
        None => at - 1.0,
    };
    if neighbor.is_some_and(|&n| position == at || position == n) {
        return Err(format!(
            "no position left between {anchor} and its neighbor; \
             move one of them elsewhere first"
        )
        .into());
    }
    Ok(position)
}

/// Find the id of the `<issue> <kind> <related>` relation in a
/// `RelationLookup` response for `issue`. `related` and `similar` have no
/// direction, so they also match a relation created from the other side.
fn find_relation(
    data: &serde_json::Value,
    issue: &str,
    kind: &str,
    related: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let matching = |list: &str, other_end: &str| {
        data["issue"][list]["nodes"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|r| r["type"] == kind && names_issue(&r[other_end], related))
            .and_then(|r| r["id"].as_str())
            .map(str::to_owned)
    };
    if let Some(id) = matching("relations", "relatedIssue") {
        return Ok(id);
    }
    let reverse = matching("inverseRelations", "issue");
    match reverse {
        Some(id) if matches!(kind, "related" | "similar") => Ok(id),
        Some(_) => Err(crate::pipe::NotFound(format!(
            "{issue} has no {kind} relation to {related}, but {related} {kind} {issue}; \
             swap --issue and --related to delete that one"
        ))
        .into()),
        None => Err(crate::pipe::NotFound(format!(
            "{issue} has no {kind} relation to {related}; \
             see relations and inverseRelations in `foac linear issue get {issue}`"
        ))
        .into()),
    }
}

/// Build the `TeamFilter` for a `--team` value on the root `issues` and
/// `projects` queries. There Linear expands a team id to the team's
/// descendants, while a key matches the team alone, so the id filter
/// `eq_filter!` builds would return every sub-team's rows as well. A UUID
/// therefore also requires that no ancestor of the row's team is that team:
/// a team is never its own ancestor, so the team stays and its sub-teams go.
macro_rules! exact_team_filter {
    ($m:ident, $v:expr) => {{
        let v: String = $v;
        let no_ancestor_is_the_team = crate::rest::is_uuid(&v).then(|| $m::TeamCollectionFilter {
            every: Box::new(Some($m::TeamFilter {
                id: Some($m::IDComparator {
                    neq: Some(v.clone()),
                    ..Default::default()
                }),
                ..Default::default()
            })),
            ..Default::default()
        });
        $m::TeamFilter {
            ancestors: Box::new(no_ancestor_is_the_team),
            ..eq_filter!($m, TeamFilter, IDComparator, key, v)
        }
    }};
}

fn project_filter(team: Option<String>, query: Option<String>) -> project_list::ProjectFilter {
    use project_list::*;
    ProjectFilter {
        accessible_teams: Box::new(team.map(|v| TeamCollectionFilter {
            some: Box::new(Some(exact_team_filter!(project_list, v))),
            ..Default::default()
        })),
        searchable_content: query.map(|v| ContentComparator {
            contains: Some(v),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn issue_filter(
    team: Option<String>,
    assignee: Option<String>,
    state: Option<String>,
    project: Option<String>,
    label: Option<String>,
    parent: Option<String>,
    query: Option<String>,
) -> issue_list::IssueFilter {
    use issue_list::*;
    IssueFilter {
        team: Box::new(team.map(|v| exact_team_filter!(issue_list, v))),
        assignee: Box::new(assignee.map(|v| {
            if v.contains('@') {
                NullableUserFilter {
                    email: Some(StringComparator {
                        eq: Some(v),
                        ..Default::default()
                    }),
                    ..Default::default()
                }
            } else {
                eq_filter!(
                    issue_list,
                    NullableUserFilter,
                    IDComparator,
                    display_name,
                    v
                )
            }
        })),
        state: Box::new(
            state.map(|v| eq_filter!(issue_list, WorkflowStateFilter, IDComparator, name, v)),
        ),
        project: Box::new(project.map(|v| {
            eq_filter!(
                issue_list,
                NullableProjectFilter,
                EntityIdentifierIDComparator,
                name,
                v
            )
        })),
        labels: Box::new(label.map(|v| IssueLabelCollectionFilter {
            some: Box::new(Some(eq_filter!(
                issue_list,
                IssueLabelFilter,
                IDComparator,
                name,
                v
            ))),
            ..Default::default()
        })),
        // IssueIDComparator takes a UUID or an identifier like ENG-123 as is.
        parent: Box::new(parent.map(|v| NullableIssueFilter {
            id: Some(IssueIDComparator {
                eq: Some(v),
                ..Default::default()
            }),
            ..Default::default()
        })),
        searchable_content: query.map(|v| ContentComparator {
            contains: Some(v),
            ..Default::default()
        }),
        ..Default::default()
    }
}

pub fn run(
    cmd: Cmd,
    format: crate::output::Format,
    instance: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let data = match cmd {
        Cmd::Issue(cmd) => match cmd {
            IssueCmd::List {
                team,
                assignee,
                state,
                project,
                label,
                parent,
                query,
                page,
            } => exec::<IssueList>(
                instance,
                issue_list::Variables {
                    first: Some(page.limit),
                    after: page.after,
                    filter: Some(issue_filter(
                        team, assignee, state, project, label, parent, query,
                    )),
                },
            ),
            IssueCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    let mut data = exec::<IssueGet>(instance, issue_get::Variables { id })?;
                    sort_children(&mut data);
                    Ok(data)
                });
            }
            IssueCmd::Create { team, title, opts } => {
                use issue_create::*;
                let sub_issue_sort_order =
                    place_sub_issue(instance, None, opts.parent.as_deref(), &opts)?;
                exec::<IssueCreate>(
                    instance,
                    Variables {
                        input: IssueCreateInput {
                            team_id: team,
                            title: Some(title),
                            description: opts.description,
                            assignee_id: opts.assignee,
                            state_id: opts.state,
                            priority: opts.priority,
                            parent_id: opts.parent,
                            project_id: opts.project,
                            label_ids: opts.labels,
                            due_date: opts.due_date,
                            estimate: opts.estimate,
                            cycle_id: opts.cycle,
                            sub_issue_sort_order,
                            ..Default::default()
                        },
                    },
                )
            }
            IssueCmd::Update {
                id,
                title,
                opts,
                remove_labels,
            } => {
                use issue_update::*;
                let sub_issue_sort_order =
                    place_sub_issue(instance, Some(&id), opts.parent.as_deref(), &opts)?;
                exec::<IssueUpdate>(
                    instance,
                    Variables {
                        id,
                        input: IssueUpdateInput {
                            title,
                            description: opts.description,
                            assignee_id: opts.assignee,
                            state_id: opts.state,
                            priority: opts.priority,
                            parent_id: opts.parent,
                            project_id: opts.project,
                            label_ids: opts.labels,
                            removed_label_ids: remove_labels,
                            due_date: opts.due_date,
                            estimate: opts.estimate,
                            cycle_id: opts.cycle,
                            sub_issue_sort_order,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::Comment(cmd) => match cmd {
            CommentCmd::List { issue, page } => exec::<CommentList>(
                instance,
                comment_list::Variables {
                    issue_id: issue,
                    first: Some(page.limit),
                    after: page.after,
                },
            ),
            CommentCmd::Create {
                issue,
                body,
                files,
                parent,
            } => {
                use comment_create::*;
                let body = with_file_links(instance, body, files)?;
                exec::<CommentCreate>(
                    instance,
                    Variables {
                        input: CommentCreateInput {
                            issue_id: Some(issue),
                            body: Some(body),
                            parent_id: parent,
                            ..Default::default()
                        },
                    },
                )
            }
            CommentCmd::Update { id, body } => {
                use comment_update::*;
                exec::<CommentUpdate>(
                    instance,
                    Variables {
                        id,
                        input: CommentUpdateInput {
                            body: Some(body),
                            ..Default::default()
                        },
                    },
                )
            }
            CommentCmd::Delete { id } => {
                exec::<CommentDelete>(instance, comment_delete::Variables { id })
            }
        },
        Cmd::Project(cmd) => match cmd {
            ProjectCmd::List { team, query, page } => exec::<ProjectList>(
                instance,
                project_list::Variables {
                    first: Some(page.limit),
                    after: page.after,
                    filter: Some(project_filter(team, query)),
                },
            ),
            ProjectCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<ProjectGet>(instance, project_get::Variables { id })
                });
            }
            ProjectCmd::Create {
                name,
                teams,
                description,
                lead,
                status,
                start_date,
                target_date,
            } => {
                use project_create::*;
                exec::<ProjectCreate>(
                    instance,
                    Variables {
                        input: ProjectCreateInput {
                            name,
                            team_ids: teams,
                            description,
                            lead_id: lead,
                            status_id: status,
                            start_date,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
            ProjectCmd::Update {
                id,
                name,
                description,
                lead,
                status,
                start_date,
                target_date,
            } => {
                use project_modify::*;
                exec::<ProjectModify>(
                    instance,
                    Variables {
                        id,
                        input: ProjectUpdateInput {
                            name,
                            description,
                            lead_id: lead,
                            status_id: status,
                            start_date,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::Team(cmd) => match cmd {
            TeamCmd::List { page } => exec::<TeamList>(
                instance,
                team_list::Variables {
                    first: Some(page.limit),
                    after: page.after,
                },
            ),
            TeamCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<TeamGet>(instance, team_get::Variables { id })
                });
            }
        },
        Cmd::User(cmd) => match cmd {
            UserCmd::List { page } => exec::<UserList>(
                instance,
                user_list::Variables {
                    first: Some(page.limit),
                    after: page.after,
                },
            ),
            UserCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<UserGet>(instance, user_get::Variables { id })
                });
            }
        },
        Cmd::Workspace(WorkspaceCmd::Get) => {
            exec::<WorkspaceGet>(instance, workspace_get::Variables {})
        }
        Cmd::Cycle(CycleCmd::List { team, page }) => exec::<CycleList>(
            instance,
            cycle_list::Variables {
                team_id: team,
                first: Some(page.limit),
                after: page.after,
            },
        ),
        Cmd::Label(cmd) => match cmd {
            LabelCmd::List { team, page } => {
                use label_list::*;
                let filter = team.map(|v| IssueLabelFilter {
                    team: Box::new(Some(eq_filter!(
                        label_list,
                        NullableTeamFilter,
                        IDComparator,
                        key,
                        v
                    ))),
                    ..Default::default()
                });
                exec::<LabelList>(
                    instance,
                    Variables {
                        first: Some(page.limit),
                        after: page.after,
                        filter,
                    },
                )
            }
            LabelCmd::Create {
                name,
                team,
                color,
                description,
            } => {
                use label_create::*;
                exec::<LabelCreate>(
                    instance,
                    Variables {
                        input: IssueLabelCreateInput {
                            name,
                            team_id: team,
                            color,
                            description,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::Status(cmd) => match cmd {
            StatusCmd::List { team, page } => {
                use status_list::*;
                let filter = team.map(|v| WorkflowStateFilter {
                    team: Box::new(Some(eq_filter!(
                        status_list,
                        TeamFilter,
                        IDComparator,
                        key,
                        v
                    ))),
                    ..Default::default()
                });
                exec::<StatusList>(
                    instance,
                    Variables {
                        first: Some(page.limit),
                        after: page.after,
                        filter,
                    },
                )
            }
            StatusCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<StatusGet>(instance, status_get::Variables { id })
                });
            }
        },
        Cmd::Document(cmd) => match cmd {
            DocumentCmd::List {
                project,
                initiative,
                page,
            } => {
                use document_list::*;
                let filter = DocumentFilter {
                    project: Box::new(project.map(|v| {
                        eq_filter!(
                            document_list,
                            ProjectFilter,
                            EntityIdentifierIDComparator,
                            name,
                            v
                        )
                    })),
                    initiative: Box::new(initiative.map(|v| {
                        eq_filter!(
                            document_list,
                            InitiativeFilter,
                            EntityIdentifierIDComparator,
                            name,
                            v
                        )
                    })),
                    ..Default::default()
                };
                exec::<DocumentList>(
                    instance,
                    Variables {
                        first: Some(page.limit),
                        after: page.after,
                        filter: Some(filter),
                    },
                )
            }
            DocumentCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<DocumentGet>(instance, document_get::Variables { id })
                });
            }
            DocumentCmd::Create {
                title,
                content,
                project,
                initiative,
                parent,
            } => {
                use document_create::*;
                exec::<DocumentCreate>(
                    instance,
                    Variables {
                        input: DocumentCreateInput {
                            title,
                            content,
                            project_id: project,
                            initiative_id: initiative,
                            parent_document_id: parent,
                            ..Default::default()
                        },
                    },
                )
            }
            DocumentCmd::Update {
                id,
                title,
                content,
                parent,
            } => {
                use document_update::*;
                exec::<DocumentUpdate>(
                    instance,
                    Variables {
                        id,
                        input: DocumentUpdateInput {
                            title,
                            content,
                            parent_document_id: parent,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::Initiative(cmd) => match cmd {
            InitiativeCmd::List { page } => exec::<InitiativeList>(
                instance,
                initiative_list::Variables {
                    first: Some(page.limit),
                    after: page.after,
                },
            ),
            InitiativeCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<InitiativeGet>(instance, initiative_get::Variables { id })
                });
            }
            InitiativeCmd::Create {
                name,
                description,
                target_date,
            } => {
                use initiative_create::*;
                exec::<InitiativeCreate>(
                    instance,
                    Variables {
                        input: InitiativeCreateInput {
                            name,
                            description,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
            InitiativeCmd::Update {
                id,
                name,
                description,
                target_date,
            } => {
                use initiative_modify::*;
                exec::<InitiativeModify>(
                    instance,
                    Variables {
                        id,
                        input: InitiativeUpdateInput {
                            name,
                            description,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::Milestone(cmd) => match cmd {
            MilestoneCmd::List { project, page } => {
                use milestone_list::*;
                let filter = project.map(|v| ProjectMilestoneFilter {
                    project: Box::new(Some(eq_filter!(
                        milestone_list,
                        NullableProjectFilter,
                        EntityIdentifierIDComparator,
                        name,
                        v
                    ))),
                    ..Default::default()
                });
                exec::<MilestoneList>(
                    instance,
                    Variables {
                        first: Some(page.limit),
                        after: page.after,
                        filter,
                    },
                )
            }
            MilestoneCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<MilestoneGet>(instance, milestone_get::Variables { id })
                });
            }
            MilestoneCmd::Create {
                project,
                name,
                description,
                target_date,
            } => {
                use milestone_create::*;
                exec::<MilestoneCreate>(
                    instance,
                    Variables {
                        input: ProjectMilestoneCreateInput {
                            project_id: project,
                            name,
                            description,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
            MilestoneCmd::Update {
                id,
                name,
                description,
                target_date,
            } => {
                use milestone_update::*;
                exec::<MilestoneUpdate>(
                    instance,
                    Variables {
                        id,
                        input: ProjectMilestoneUpdateInput {
                            name,
                            description,
                            target_date,
                            ..Default::default()
                        },
                    },
                )
            }
        },
        Cmd::ProjectLabel(ProjectLabelCmd::List { page }) => exec::<ProjectLabelList>(
            instance,
            project_label_list::Variables {
                first: Some(page.limit),
                after: page.after,
            },
        ),
        Cmd::StatusUpdate(cmd) => match cmd {
            StatusUpdateCmd::Get {
                id,
                initiative,
                from,
            } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    if initiative {
                        exec::<InitiativeStatusUpdateGet>(
                            instance,
                            initiative_status_update_get::Variables { id },
                        )
                    } else {
                        exec::<StatusUpdateGet>(instance, status_update_get::Variables { id })
                    }
                });
            }
            StatusUpdateCmd::Create {
                project: Some(project),
                initiative: None,
                body,
                health,
            } => {
                use status_update_create::*;
                exec::<StatusUpdateCreate>(
                    instance,
                    Variables {
                        input: ProjectUpdateCreateInput {
                            project_id: project,
                            body: Some(body),
                            health: health.map(parse_enum).transpose()?,
                            ..Default::default()
                        },
                    },
                )
            }
            StatusUpdateCmd::Create {
                initiative: Some(initiative),
                body,
                health,
                ..
            } => {
                use initiative_status_update_create::*;
                exec::<InitiativeStatusUpdateCreate>(
                    instance,
                    Variables {
                        input: InitiativeUpdateCreateInput {
                            initiative_id: initiative,
                            body: Some(body),
                            health: health.map(parse_enum).transpose()?,
                            ..Default::default()
                        },
                    },
                )
            }
            StatusUpdateCmd::Create { .. } => {
                unreachable!("clap enforces --project xor --initiative")
            }
            StatusUpdateCmd::Update {
                id,
                initiative: false,
                body,
                health,
            } => {
                use status_update_modify::*;
                exec::<StatusUpdateModify>(
                    instance,
                    Variables {
                        id,
                        input: ProjectUpdateUpdateInput {
                            body,
                            health: health.map(parse_enum).transpose()?,
                        },
                    },
                )
            }
            StatusUpdateCmd::Update {
                id,
                initiative: true,
                body,
                health,
            } => {
                use initiative_status_update_modify::*;
                exec::<InitiativeStatusUpdateModify>(
                    instance,
                    Variables {
                        id,
                        input: InitiativeUpdateUpdateInput {
                            body,
                            health: health.map(parse_enum).transpose()?,
                        },
                    },
                )
            }
            StatusUpdateCmd::Delete {
                id,
                initiative: false,
            } => exec::<StatusUpdateArchive>(instance, status_update_archive::Variables { id }),
            StatusUpdateCmd::Delete {
                id,
                initiative: true,
            } => exec::<InitiativeStatusUpdateArchive>(
                instance,
                initiative_status_update_archive::Variables { id },
            ),
        },
        Cmd::Attachment(cmd) => match cmd {
            AttachmentCmd::Get { id, from } => {
                return crate::pipe::run_get(id, from, format, |id| {
                    exec::<AttachmentGet>(instance, attachment_get::Variables { id })
                });
            }
            AttachmentCmd::Create {
                issue,
                url,
                file,
                title,
                subtitle,
            } => {
                use attachment_create::*;
                let (url, title) = match (url, file) {
                    (Some(url), None) => (url, title),
                    (None, Some(path)) => {
                        let file = crate::file::Upload::read(&path)?;
                        let title = title.unwrap_or_else(|| file.filename.clone());
                        (asset_url(&upload(instance, file)?)?, Some(title))
                    }
                    _ => unreachable!("clap enforces --url xor --file"),
                };
                let title = title.expect("clap requires --title without --file");
                exec::<AttachmentCreate>(
                    instance,
                    Variables {
                        input: AttachmentCreateInput {
                            issue_id: issue,
                            url,
                            title,
                            subtitle,
                            ..Default::default()
                        },
                    },
                )
            }
            AttachmentCmd::Delete { id } => {
                exec::<AttachmentDelete>(instance, attachment_delete::Variables { id })
            }
        },
        Cmd::File(cmd) => match cmd {
            FileCmd::Upload { path } => upload(instance, crate::file::Upload::read(&path)?),
            FileCmd::Download { url, output } => {
                let url = linear_upload_url(&url)?;
                let response = reqwest::blocking::Client::new()
                    .get(url)
                    .header("Authorization", crate::auth::linear_token(instance)?)
                    .send()?;
                crate::file::save(response, &output.output)
            }
        },
        Cmd::Relation(cmd) => match cmd {
            RelationCmd::Create {
                issue,
                kind,
                related,
            } => {
                use relation_create::*;
                exec::<RelationCreate>(
                    instance,
                    Variables {
                        input: IssueRelationCreateInput {
                            issue_id: issue,
                            related_issue_id: related,
                            type_: parse_enum(kind)?,
                            id: None,
                        },
                    },
                )
            }
            RelationCmd::Delete {
                id,
                issue,
                kind,
                related,
            } => {
                let id = match (id, issue, kind, related) {
                    (Some(id), ..) => id,
                    (None, Some(issue), Some(kind), Some(related)) => {
                        let data = exec::<RelationLookup>(
                            instance,
                            relation_lookup::Variables { id: issue.clone() },
                        )?;
                        find_relation(&data, &issue, &kind, &related)?
                    }
                    // clap requires the UUID or all three of --issue/--type/--related.
                    _ => unreachable!(),
                };
                exec::<RelationDelete>(instance, relation_delete::Variables { id })
            }
        },
    }?;
    crate::output::print(&data, format);
    Ok(())
}

pub(crate) fn auth_identity(
    token: &str,
) -> Result<serde_json::Value, crate::auth::ValidationError> {
    auth_identity_at(token, API_URL)
}

fn auth_identity_at(
    token: &str,
    api_url: &str,
) -> Result<serde_json::Value, crate::auth::ValidationError> {
    let response = reqwest::blocking::Client::new()
        .post(api_url)
        .header("Authorization", token)
        .json(&WorkspaceGet::build_query(workspace_get::Variables {}))
        .send()
        .map_err(|error| crate::auth::ValidationError::Failed(error.to_string()))?;
    let status = response.status();
    let body: serde_json::Value = response
        .json()
        .map_err(|error| crate::auth::ValidationError::Failed(error.to_string()))?;
    if status == reqwest::StatusCode::UNAUTHORIZED {
        return Err(crate::auth::ValidationError::Rejected(body.to_string()));
    }
    if !status.is_success() {
        return Err(crate::auth::ValidationError::Failed(body.to_string()));
    }
    if body.get("errors").is_some_and(|errors| !errors.is_null()) {
        return Err(crate::auth::ValidationError::Failed(body.to_string()));
    }
    Ok(body["data"].clone())
}

/// Upload a file to Linear's storage in its two steps: `fileUpload` reserves
/// a signed slot, then the bytes are PUT to it. Returns the `fileUpload` data
/// minus the spent `uploadUrl` and `headers`, which are single-use and would
/// let anyone holding them overwrite the file until they expire.
fn upload(
    instance: &str,
    file: crate::file::Upload,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let mut data = exec::<FileUpload>(
        instance,
        file_upload::Variables {
            content_type: file.content_type.clone(),
            filename: file.filename.clone(),
            size: i64::try_from(file.bytes.len())?,
        },
    )?;
    if !data["fileUpload"]["uploadFile"].is_object() {
        return Err(format!("Linear could not prepare an upload: {data}").into());
    }
    let slot = data["fileUpload"]["uploadFile"]
        .as_object_mut()
        .expect("checked above");
    let upload_url = slot.remove("uploadUrl");
    let headers = slot.remove("headers").unwrap_or_default();
    let upload_url = upload_url
        .as_ref()
        .and_then(serde_json::Value::as_str)
        .ok_or("Linear's upload slot has no uploadUrl")?;
    put_upload(upload_url, &headers, file)?;
    Ok(data)
}

/// PUT the file's bytes to the signed URL with the headers Linear requires.
fn put_upload(
    url: &str,
    headers: &serde_json::Value,
    file: crate::file::Upload,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut request = reqwest::blocking::Client::new()
        .put(url)
        .header(reqwest::header::CONTENT_TYPE, &file.content_type)
        .header(reqwest::header::CACHE_CONTROL, "public, max-age=31536000");
    for header in headers.as_array().into_iter().flatten() {
        if let (Some(key), Some(value)) = (header["key"].as_str(), header["value"].as_str()) {
            request = request.header(key, value);
        }
    }
    let response = request.body(file.bytes).send()?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "uploading {} failed with HTTP {status}: {}",
            file.filename,
            response.text()?
        )
        .into());
    }
    Ok(())
}

fn asset_url(data: &serde_json::Value) -> Result<String, Box<dyn std::error::Error>> {
    data["fileUpload"]["uploadFile"]["assetUrl"]
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| format!("Linear returned no assetUrl: {data}").into())
}

/// Upload each file and append a Markdown link to it, one paragraph each,
/// the way Linear's editor embeds files: images as `![name](url)` so they
/// render inline, anything else as `[name](url)`.
fn with_file_links(
    instance: &str,
    body: Option<String>,
    files: Vec<std::path::PathBuf>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut parts: Vec<String> = body.into_iter().collect();
    for path in files {
        let file = crate::file::Upload::read(&path)?;
        let (name, image) = (file.filename.clone(), file.is_image());
        parts.push(file_link(
            &name,
            image,
            &asset_url(&upload(instance, file)?)?,
        ));
    }
    Ok(parts.join("\n\n"))
}

fn file_link(name: &str, image: bool, url: &str) -> String {
    let name = name
        .replace('\\', "\\\\")
        .replace('[', "\\[")
        .replace(']', "\\]");
    format!("{}[{name}]({url})", if image { "!" } else { "" })
}

/// Accept only https URLs on Linear's upload host: downloads carry the API
/// key, which must never reach a third-party URL an attachment points at.
fn linear_upload_url(url: &str) -> Result<reqwest::Url, Box<dyn std::error::Error>> {
    let parsed = reqwest::Url::parse(url).map_err(|error| format!("{url}: {error}"))?;
    if parsed.scheme() == "https" && parsed.host_str() == Some(UPLOADS_HOST) {
        Ok(parsed)
    } else {
        Err(format!(
            "{url} is not a Linear-hosted file; only https://{UPLOADS_HOST}/... URLs \
             can be downloaded with the Linear API key, fetch other URLs directly"
        )
        .into())
    }
}

/// Parse a CLI string into a generated GraphQL enum (e.g. "onTrack") via serde.
fn parse_enum<T: serde::de::DeserializeOwned>(s: String) -> Result<T, Box<dyn std::error::Error>> {
    Ok(serde_json::from_value(serde_json::Value::String(s))?)
}

/// POST a compile-time-checked query to Linear, print the `data` JSON on stdout.
fn exec<Q: GraphQLQuery>(
    instance: &str,
    variables: Q::Variables,
) -> Result<serde_json::Value, Box<dyn std::error::Error>> {
    let key = crate::auth::linear_token(instance)?;
    let response = reqwest::blocking::Client::new()
        .post(API_URL)
        // Personal API keys are sent bare, no "Bearer" prefix.
        .header("Authorization", key)
        .json(&Q::build_query(variables))
        .send()?;
    let status = response.status();
    let mut body: serde_json::Value = response.json()?;
    if !status.is_success() || body.get("errors").is_some_and(|e| !e.is_null()) {
        let text = body.to_string();
        // ponytail: Linear only signals a missing entity in the error text
        // ("Entity not found: Issue - ..."); there is no typed code to match.
        if text.contains("Entity not found") {
            return Err(crate::pipe::NotFound(text).into());
        }
        return Err(text.into());
    }
    Ok(body["data"].take())
}

pub fn authenticated() -> bool {
    crate::auth::linear_token(crate::provider::DEFAULT_INSTANCE).is_ok()
        || crate::auth::vendor_has_stored_instances("linear")
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc;

    use super::*;

    #[test]
    fn issue_filter_maps_flags_to_variables() {
        let q = IssueList::build_query(issue_list::Variables {
            first: Some(5),
            after: None,
            filter: Some(issue_filter(
                Some("ENG".into()),
                Some("someone@example.com".into()),
                None,
                None,
                Some("Bug".into()),
                Some("ENG-123".into()),
                None,
            )),
        });
        let v = serde_json::to_value(&q).unwrap();
        let filter = &v["variables"]["filter"];
        assert_eq!(filter["team"]["key"]["eq"], "ENG");
        assert_eq!(filter["assignee"]["email"]["eq"], "someone@example.com");
        assert_eq!(filter["labels"]["some"]["name"]["eq"], "Bug");
        assert_eq!(filter["parent"]["id"]["eq"], "ENG-123");
        // Unset optional fields must be omitted entirely, not sent as null:
        // null values in update inputs would wipe data server-side.
        assert_eq!(filter.as_object().unwrap().len(), 4);
        assert!(v["variables"].get("after").is_none());
    }

    #[test]
    fn team_uuid_filters_leave_out_sub_teams() {
        // On the root `issues` and `projects` queries Linear expands a team
        // id to the team's descendants, while a key matches the team alone.
        // A UUID therefore carries a clause that removes the descendants, so
        // both spellings of a team select the same rows.
        let uuid = "4b5c0c3e-9d1f-4c8e-8f0a-2d6b7e1a9c55";
        let exact = serde_json::json!({
            "id": {"eq": uuid},
            "ancestors": {"every": {"id": {"neq": uuid}}},
        });
        let issues = serde_json::to_value(issue_filter(
            Some(uuid.into()),
            None,
            None,
            None,
            None,
            None,
            None,
        ))
        .unwrap();
        assert_eq!(issues["team"], exact);
        let projects = serde_json::to_value(project_filter(Some(uuid.into()), None)).unwrap();
        assert_eq!(projects["accessibleTeams"]["some"], exact);
        // A key is exact already and is sent as before.
        let projects = serde_json::to_value(project_filter(Some("ENG".into()), None)).unwrap();
        assert_eq!(
            projects["accessibleTeams"]["some"],
            serde_json::json!({"key": {"eq": "ENG"}})
        );
    }

    #[test]
    fn remove_label_sends_only_the_labels_to_take_off() {
        #[derive(clap::Parser)]
        struct Cli {
            #[command(subcommand)]
            cmd: Cmd,
        }
        let parse = |args: &[&str]| {
            <Cli as clap::Parser>::try_parse_from(
                ["linear", "issue", "update", "ENG-1"].iter().chain(args),
            )
        };
        let Cmd::Issue(IssueCmd::Update { remove_labels, .. }) =
            parse(&["--remove-label", "a", "--remove-label", "b"])
                .unwrap()
                .cmd
        else {
            panic!("expected issue update");
        };
        let q = IssueUpdate::build_query(issue_update::Variables {
            id: "ENG-1".into(),
            input: issue_update::IssueUpdateInput {
                removed_label_ids: remove_labels,
                ..Default::default()
            },
        });
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(
            v["variables"]["input"],
            serde_json::json!({"removedLabelIds": ["a", "b"]})
        );
        // Replacing and removing in one call is ambiguous; clap refuses it.
        assert!(parse(&["--label", "a", "--remove-label", "b"]).is_err());
    }

    #[test]
    fn relation_type_serializes_as_the_graphql_enum() {
        let q = RelationCreate::build_query(relation_create::Variables {
            input: relation_create::IssueRelationCreateInput {
                id: None,
                issue_id: "ENG-1".into(),
                related_issue_id: "ENG-2".into(),
                type_: parse_enum("blocks".into()).unwrap(),
            },
        });
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(
            v["variables"]["input"],
            serde_json::json!({"issueId": "ENG-1", "relatedIssueId": "ENG-2", "type": "blocks"})
        );
    }

    #[test]
    fn relation_delete_takes_a_uuid_or_the_create_triple() {
        #[derive(clap::Parser)]
        struct Cli {
            #[command(subcommand)]
            cmd: Cmd,
        }
        let parse = |args: &[&str]| {
            <Cli as clap::Parser>::try_parse_from(
                ["linear", "relation", "delete"].iter().chain(args),
            )
        };
        assert!(parse(&["some-uuid"]).is_ok());
        assert!(parse(&["--issue", "ENG-1", "--type", "blocks", "--related", "ENG-2"]).is_ok());
        // Nothing, a partial triple, or both forms at once are refused.
        assert!(parse(&[]).is_err());
        assert!(parse(&["--issue", "ENG-1", "--type", "blocks"]).is_err());
        assert!(parse(&["--type", "blocks", "--related", "ENG-2"]).is_err());
        assert!(
            parse(&[
                "some-uuid",
                "--issue",
                "ENG-1",
                "--type",
                "blocks",
                "--related",
                "ENG-2"
            ])
            .is_err()
        );
    }

    #[test]
    fn find_relation_matches_the_create_direction() {
        // ENG-1 blocks ENG-2, ENG-3 blocks ENG-1, ENG-4 is related to ENG-1
        // (created from ENG-4's side).
        let node = |id: &str, kind: &str, from: &str, to: &str| {
            serde_json::json!({"id": id, "type": kind,
                "issue": {"id": format!("{from}-uuid"), "identifier": from},
                "relatedIssue": {"id": format!("{to}-uuid"), "identifier": to}})
        };
        let data = serde_json::json!({"issue": {
            "relations": {"nodes": [node("r1", "blocks", "ENG-1", "ENG-2")]},
            "inverseRelations": {"nodes": [
                node("r2", "blocks", "ENG-3", "ENG-1"),
                node("r3", "related", "ENG-4", "ENG-1"),
            ]},
        }});
        let find = |kind, related| find_relation(&data, "ENG-1", kind, related);
        assert_eq!(find("blocks", "ENG-2").unwrap(), "r1");
        assert_eq!(find("blocks", "eng-2").unwrap(), "r1");
        assert_eq!(find("blocks", "ENG-2-uuid").unwrap(), "r1");
        // Undirected types match from either side.
        assert_eq!(find("related", "ENG-4").unwrap(), "r3");
        // A blocks relation running the other way is not deleted, but named.
        let err = find("blocks", "ENG-3").unwrap_err();
        assert!(err.is::<crate::pipe::NotFound>());
        assert!(err.to_string().contains("swap --issue and --related"));
        // Wrong type or no relation at all.
        assert!(find("duplicate", "ENG-2").is_err());
        assert!(find("blocks", "ENG-9").is_err());
    }

    /// A `SubIssueSiblings` response for `anchor` under ENG-1, whose children
    /// are listed in creation order, not position order.
    fn siblings(anchor: &str, children: &[(&str, f64)]) -> serde_json::Value {
        let nodes: Vec<_> = children
            .iter()
            .map(|(key, order)| {
                serde_json::json!({"id": format!("{key}-uuid"), "identifier": key,
                    "subIssueSortOrder": order})
            })
            .collect();
        serde_json::json!({"issue": {
            "id": format!("{anchor}-uuid"), "identifier": anchor,
            "parent": {"id": "ENG-1-uuid", "identifier": "ENG-1", "children": {
                "nodes": nodes, "pageInfo": {"hasNextPage": false}}},
        }})
    }

    #[test]
    fn sub_issue_position_lands_between_the_anchor_and_its_neighbor() {
        // Shown order: ENG-3 (-1), ENG-2 (0), ENG-5 (10), ENG-4 (20).
        let list = [
            ("ENG-2", 0.0),
            ("ENG-3", -1.0),
            ("ENG-4", 20.0),
            ("ENG-5", 10.0),
        ];
        let place = |issue, anchor: &str, after| {
            sub_issue_position(&siblings(anchor, &list), issue, None, anchor, after).unwrap()
        };
        assert_eq!(place(Some("ENG-4"), "ENG-2", true), 5.0);
        assert_eq!(place(Some("ENG-4"), "ENG-2", false), -0.5);
        // At either end, one step past the anchor.
        assert_eq!(place(Some("ENG-2"), "ENG-4", true), 21.0);
        assert_eq!(place(Some("ENG-2"), "ENG-3", false), -2.0);
        // The moved issue is not its own neighbor: ENG-5 sits right after
        // ENG-2 already, so after ENG-2 means before ENG-4.
        assert_eq!(place(Some("eng-5"), "ENG-2", true), 10.0);
        assert_eq!(place(Some("ENG-5-uuid"), "ENG-2", true), 10.0);
    }

    #[test]
    fn sub_issue_position_checks_the_parent() {
        let list = [("ENG-2", 0.0), ("ENG-3", 1.0)];
        let data = siblings("ENG-2", &list);
        let place = |issue, parent| sub_issue_position(&data, issue, parent, "ENG-2", true);
        // Not in the list: refused unless --parent names the anchor's parent.
        let err = place(Some("ENG-9"), None).unwrap_err().to_string();
        assert!(err.contains("add --parent ENG-1"), "{err}");
        assert_eq!(place(Some("ENG-9"), Some("ENG-1")).unwrap(), 0.5);
        assert_eq!(place(Some("ENG-9"), Some("ENG-1-uuid")).unwrap(), 0.5);
        assert!(place(Some("ENG-9"), Some("ENG-7")).is_err());
        // On create the issue is in no list yet, so --parent is required.
        let err = place(None, None).unwrap_err().to_string();
        assert!(err.contains("on create needs --parent ENG-1"), "{err}");
        assert_eq!(place(None, Some("ENG-1")).unwrap(), 0.5);
        // Relative to itself, to an issue without a parent, or to a list
        // larger than one page: refused.
        assert!(place(Some("ENG-2"), None).is_err());
        let mut orphan = data.clone();
        orphan["issue"]["parent"] = serde_json::Value::Null;
        assert!(sub_issue_position(&orphan, Some("ENG-3"), None, "ENG-2", true).is_err());
        let mut long = data.clone();
        long["issue"]["parent"]["children"]["pageInfo"]["hasNextPage"] = true.into();
        assert!(sub_issue_position(&long, Some("ENG-3"), None, "ENG-2", true).is_err());
    }

    #[test]
    fn before_and_after_set_only_the_sub_issue_sort_order() {
        #[derive(clap::Parser)]
        struct Cli {
            #[command(subcommand)]
            cmd: Cmd,
        }
        let parse = |args: &[&str]| {
            <Cli as clap::Parser>::try_parse_from(
                ["linear", "issue", "update", "ENG-4"].iter().chain(args),
            )
        };
        assert!(parse(&["--after", "ENG-2"]).is_ok());
        assert!(parse(&["--before", "ENG-2"]).is_ok());
        assert!(parse(&["--before", "ENG-2", "--after", "ENG-3"]).is_err());
        let q = IssueUpdate::build_query(issue_update::Variables {
            id: "ENG-4".into(),
            input: issue_update::IssueUpdateInput {
                sub_issue_sort_order: Some(5.0),
                ..Default::default()
            },
        });
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(
            v["variables"]["input"],
            serde_json::json!({"subIssueSortOrder": 5.0})
        );
    }

    #[test]
    fn document_parent_and_initiative_send_only_their_ids() {
        let q = DocumentUpdate::build_query(document_update::Variables {
            id: "doc-1".into(),
            input: document_update::DocumentUpdateInput {
                parent_document_id: Some("doc-0".into()),
                ..Default::default()
            },
        });
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(
            v["variables"]["input"],
            serde_json::json!({"parentDocumentId": "doc-0"})
        );

        // initiativeId is foac's patch on the vendored schema (Linear no
        // longer publishes it); a refresh that drops it fails to compile.
        let q = DocumentCreate::build_query(document_create::Variables {
            input: document_create::DocumentCreateInput {
                title: "Plan".into(),
                initiative_id: Some("init-1".into()),
                ..Default::default()
            },
        });
        let v = serde_json::to_value(&q).unwrap();
        assert_eq!(
            v["variables"]["input"],
            serde_json::json!({"title": "Plan", "initiativeId": "init-1"})
        );
    }

    #[test]
    fn issue_get_lists_children_in_sub_issue_order() {
        let mut data = serde_json::json!({"issue": {"children": {"nodes": [
            {"identifier": "ENG-2", "subIssueSortOrder": 3.0},
            {"identifier": "ENG-3", "subIssueSortOrder": null},
            {"identifier": "ENG-4", "subIssueSortOrder": -1.5},
        ]}}});
        sort_children(&mut data);
        let order: Vec<_> = data["issue"]["children"]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| n["identifier"].as_str().unwrap())
            .collect();
        assert_eq!(order, ["ENG-4", "ENG-2", "ENG-3"]);
    }

    #[test]
    fn validates_linear_identity_and_rejects_bad_credentials() {
        let body = r#"{"data":{"organization":{"id":"workspace-id","name":"Workspace","urlKey":"workspace","createdAt":"2026-01-01T00:00:00Z"},"viewer":{"id":"user-id","name":"User","displayName":"Display","email":"user@example.com"}}}"#;
        let (url, request_rx, server) = test_api("200 OK", body);
        let identity = auth_identity_at("linear-token", &url).unwrap();
        server.join().unwrap();
        let request = request_rx.recv().unwrap().to_ascii_lowercase();
        assert!(request.contains("authorization: linear-token"));
        assert_eq!(identity["viewer"]["id"], "user-id");

        let (url, _, server) = test_api("401 Unauthorized", r#"{"error":"invalid"}"#);
        let error = auth_identity_at("bad-token", &url).unwrap_err();
        server.join().unwrap();
        assert!(matches!(error, crate::auth::ValidationError::Rejected(_)));

        let (url, _, server) = test_api(
            "200 OK",
            r#"{"errors":[{"message":"provider failure"}],"data":null}"#,
        );
        let error = auth_identity_at("token", &url).unwrap_err();
        server.join().unwrap();
        assert!(matches!(error, crate::auth::ValidationError::Failed(_)));
    }

    #[test]
    fn file_links_embed_images_and_escape_names() {
        assert_eq!(
            file_link("shot.png", true, "https://uploads.linear.app/a/b"),
            "![shot.png](https://uploads.linear.app/a/b)"
        );
        assert_eq!(
            file_link("log [1].txt", false, "https://uploads.linear.app/c"),
            "[log \\[1\\].txt](https://uploads.linear.app/c)"
        );
    }

    #[test]
    fn downloads_send_the_key_only_to_linear_uploads() {
        assert!(linear_upload_url("https://uploads.linear.app/org/file").is_ok());
        for url in [
            "http://uploads.linear.app/org/file",
            "https://uploads.linear.app.evil.example/file",
            "https://github.com/org/repo/pull/1",
            "not a url",
        ] {
            assert!(linear_upload_url(url).is_err(), "{url} must be refused");
        }
    }

    #[test]
    fn put_upload_sends_bytes_with_linear_headers() {
        let (url, request_rx, server) = test_api("200 OK", "");
        let file = crate::file::Upload {
            filename: "shot.png".into(),
            content_type: "image/png".into(),
            bytes: b"png-bytes".to_vec(),
        };
        let headers = serde_json::json!([
            {"key": "x-goog-content-length-range", "value": "9,9"},
            {"key": "Content-Disposition", "value": "attachment; filename=\"shot.png\""},
        ]);
        put_upload(&url, &headers, file).unwrap();
        server.join().unwrap();
        let request = request_rx.recv().unwrap();
        let lower = request.to_ascii_lowercase();
        assert!(request.starts_with("PUT / "));
        assert!(lower.contains("content-type: image/png"));
        assert!(lower.contains("cache-control: public, max-age=31536000"));
        assert!(lower.contains("x-goog-content-length-range: 9,9"));
        assert!(lower.contains("content-disposition: attachment; filename=\"shot.png\""));
        assert!(!lower.contains("authorization"));
        assert!(request.ends_with("\r\n\r\npng-bytes"));

        let (url, _, server) = test_api("403 Forbidden", "denied");
        let file = crate::file::Upload {
            filename: "shot.png".into(),
            content_type: "image/png".into(),
            bytes: Vec::new(),
        };
        let error = put_upload(&url, &serde_json::json!([]), file).unwrap_err();
        server.join().unwrap();
        assert!(error.to_string().contains("403"));
    }

    fn test_api(
        status: &str,
        body: &str,
    ) -> (String, mpsc::Receiver<String>, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = listener.local_addr().unwrap();
        let (request_tx, request_rx) = mpsc::channel();
        let response = format!(
            "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        );
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut request = Vec::new();
            let mut buffer = [0; 1024];
            loop {
                let read = stream.read(&mut buffer).unwrap();
                request.extend_from_slice(&buffer[..read]);
                let complete = request
                    .windows(4)
                    .position(|window| window == b"\r\n\r\n")
                    .is_some_and(|header_end| {
                        let headers = String::from_utf8_lossy(&request[..header_end]);
                        let content_length = headers.lines().find_map(|line| {
                            let (name, value) = line.split_once(':')?;
                            name.eq_ignore_ascii_case("content-length")
                                .then(|| value.trim().parse::<usize>().ok())
                                .flatten()
                        });
                        request.len() >= header_end + 4 + content_length.unwrap_or(0)
                    });
                if read == 0 || complete {
                    break;
                }
            }
            let _ = request_tx.send(String::from_utf8(request).unwrap());
            stream.write_all(response.as_bytes()).unwrap();
        });
        (format!("http://{address}/"), request_rx, server)
    }
}
