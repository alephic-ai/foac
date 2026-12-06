# Slack

`foac slack` talks to Slack's Web API with a user token (`xoxp-`): foac acts as
you, sees the channels and DMs you can see, and posts in your name. It reads
`SLACK_USER_TOKEN`, then the token saved by `foac auth slack login`. Bot tokens
(`xoxb-`) are refused. Conversation arguments accept IDs or names such as
`#eng`; `user get` accepts an ID, `@name`, display name, or email.

Slack only issues a user token through an app, so log in with one you create:
`foac auth slack login` links to Slack's app management page and prints a
ready-to-paste JSON manifest for a user-only app (no bot user) with the scopes
foac's commands need. Install the app (workspaces that require app approval
show **Request to Install** instead), then paste its User OAuth Token.

Several workspaces can be logged in at once as named instances:
`foac auth slack login --instance workb`, then `foac slack ... -i workb` (or
a `.foac.toml` `[defaults]` entry). A named instance uses only its stored
token — `SLACK_USER_TOKEN` applies to the default instance only. See
[auth.md](auth.md).

```sh
export SLACK_USER_TOKEN=xoxp-...
foac slack conversation list
foac slack message create '#eng' --body "PR is up"
foac slack message list '#eng' --thread-ts 1724432400.123456
foac slack search 'deployment in:eng'
foac slack --help
```

Slack list and search commands print `{"items":[...],"pageInfo":{...}}` and
paginate with `--limit`/`--after` using `pageInfo.endCursor`. Long message text
accepts either `--body` or `--body-file`.

## Entity relationships

Entities exposed by the CLI and how they relate. Messages are identified by
the pair (conversation, `ts`); thread replies point at their parent message
via `thread_ts`.

```mermaid
erDiagram
    CONVERSATION ||--o{ MESSAGE : holds
    MESSAGE |o--o{ MESSAGE : "thread parent of"
    MESSAGE }o--|| USER : "written by"
    MESSAGE ||--o{ REACTION : receives
    REACTION }o--|| USER : "added by"
    classDef scope fill:#bbdefb,stroke:#1565c0,color:#000
    classDef work fill:#c8e6c9,stroke:#2e7d32,color:#000
    classDef people fill:#ffe0b2,stroke:#e65100,color:#000
    classDef annotation fill:#e1bee7,stroke:#6a1b9a,color:#000
    class CONVERSATION scope
    class MESSAGE work
    class USER people
    class REACTION annotation
```
