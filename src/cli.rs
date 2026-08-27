use std::path::PathBuf;

use clap::{Args, Parser, Subcommand};

use crate::model::DetailLevel;

#[derive(Parser, Debug)]
#[command(name = "indxr", version, about = "Fast codebase indexer for AI agents")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,

    /// Root directory to index
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Output file path (default: stdout)
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Output format: markdown, json, or yaml
    #[arg(short, long, default_value = "markdown")]
    pub format: OutputFormat,

    /// Detail level: summary, signatures, or full
    #[arg(short, long, default_value = "signatures")]
    pub detail: DetailLevel,

    /// Maximum directory depth to traverse
    #[arg(long)]
    pub max_depth: Option<usize>,

    /// Skip files larger than N kilobytes
    #[arg(long, default_value = "512")]
    pub max_file_size: u64,

    /// Comma-separated list of languages to include
    #[arg(short, long, value_delimiter = ',')]
    pub languages: Option<Vec<String>>,

    /// Additional glob patterns to exclude
    #[arg(short, long)]
    pub exclude: Option<Vec<String>>,

    /// Do not respect .gitignore
    #[arg(long)]
    pub no_gitignore: bool,

    /// Disable incremental caching
    #[arg(long)]
    pub no_cache: bool,

    /// Cache directory
    #[arg(long, default_value = ".indxr-cache")]
    pub cache_dir: PathBuf,

    /// Suppress progress output
    #[arg(short, long)]
    pub quiet: bool,

    /// Print indexing statistics to stderr
    #[arg(long)]
    pub stats: bool,

    // === New filtering options ===
    /// Filter to a specific subdirectory path
    #[arg(long, value_name = "SUBPATH")]
    pub filter_path: Option<String>,

    /// Search for a specific symbol by name
    #[arg(long)]
    pub symbol: Option<String>,

    /// Filter by declaration kind (e.g., function, struct, class)
    #[arg(long)]
    pub kind: Option<String>,

    /// Only show public declarations
    #[arg(long)]
    pub public_only: bool,

    // === Git-aware diffing ===
    /// Show structural changes since a git ref (branch, tag, or commit)
    #[arg(long, value_name = "REF")]
    pub since: Option<String>,

    // === Token budget ===
    /// Maximum tokens in output (approximate, ~4 chars/token)
    #[arg(long, value_name = "N")]
    pub max_tokens: Option<usize>,

    // === Output control ===
    /// Omit import listings from output
    #[arg(long)]
    pub omit_imports: bool,

    /// Omit directory tree from output
    #[arg(long)]
    pub omit_tree: bool,

    // === Complexity hotspots ===
    /// Show complexity hotspots (most complex functions) and exit
    #[arg(long)]
    pub hotspots: bool,

    // === Dependency graph ===
    /// Output dependency graph instead of index (dot, mermaid, or json)
    #[arg(long, value_name = "FORMAT")]
    pub graph: Option<GraphFormat>,

    /// Graph granularity: file-to-file imports or symbol-to-symbol relationships (default: file)
    #[arg(long, requires = "graph", value_name = "LEVEL")]
    pub graph_level: Option<GraphLevel>,

    /// Max edge hops from scoped files in --graph mode (default: unlimited)
    #[arg(long, requires = "graph")]
    pub graph_depth: Option<usize>,
}

/// Options shared between `serve` and `watch` subcommands.
#[derive(Args, Debug, Clone)]
pub struct IndexOpts {
    /// Root directory to index/watch
    #[arg(default_value = ".")]
    pub path: PathBuf,

    /// Cache directory
    #[arg(long, default_value = ".indxr-cache")]
    pub cache_dir: PathBuf,

    /// Skip files larger than N kilobytes
    #[arg(long, default_value = "512")]
    pub max_file_size: u64,

    /// Maximum directory depth to traverse
    #[arg(long)]
    pub max_depth: Option<usize>,

    /// Additional glob patterns to exclude
    #[arg(short, long)]
    pub exclude: Option<Vec<String>>,

    /// Do not respect .gitignore
    #[arg(long)]
    pub no_gitignore: bool,

    /// Specific workspace member(s) to index (comma-separated names)
    #[arg(long, value_delimiter = ',')]
    pub member: Option<Vec<String>>,

    /// Disable workspace detection (treat root as a single project)
    #[arg(long)]
    pub no_workspace: bool,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Start MCP (Model Context Protocol) server for AI agent integration
    Serve {
        #[command(flatten)]
        opts: IndexOpts,

        /// Watch for file changes and auto-reindex
        #[arg(long)]
        watch: bool,

        /// Debounce timeout in milliseconds (requires --watch)
        #[arg(long, default_value = "300", requires = "watch")]
        debounce_ms: u64,

        /// Start Streamable HTTP server on the given address (e.g., 127.0.0.1:8080 or :8080).
        /// Requires the 'http' feature.
        #[arg(long, value_name = "ADDR")]
        http: Option<String>,

        /// Expose all tools (including specialized ones like get_hotspots,
        /// get_health, get_type_flow, get_dependency_graph, get_diff_summary,
        /// get_token_estimate). By default only the 3 compound tools are listed
        /// to reduce per-request token overhead.
        #[arg(long)]
        all_tools: bool,

        /// Automatically update the wiki when file changes are detected.
        /// Requires --watch and the wiki feature. An LLM provider must be
        /// configured via ANTHROPIC_API_KEY, OPENAI_API_KEY, or --exec.
        #[cfg(feature = "wiki")]
        #[arg(long, requires = "watch")]
        wiki_auto_update: bool,

        /// Debounce timeout for wiki auto-updates in milliseconds (default: 30000).
        /// Wiki updates are expensive LLM calls, so this is much longer than
        /// the structural reindex debounce.
        #[cfg(feature = "wiki")]
        #[arg(long, default_value = "30000")]
        wiki_debounce_ms: u64,

        /// LLM model override for wiki auto-updates.
        #[cfg(feature = "wiki")]
        #[arg(long, value_name = "MODEL")]
        wiki_model: Option<String>,

        /// External command for LLM completions (wiki auto-updates).
        /// Receives JSON on stdin, returns completion text on stdout.
        #[cfg(feature = "wiki")]
        #[arg(long, value_name = "CMD")]
        wiki_exec: Option<String>,
    },

    /// Watch for file changes and keep INDEX.md up to date
    Watch {
        #[command(flatten)]
        opts: IndexOpts,

        /// Output file path (default: INDEX.md in the root directory)
        #[arg(short, long)]
        output: Option<PathBuf>,

        /// Debounce timeout in milliseconds
        #[arg(long, default_value = "300")]
        debounce_ms: u64,

        /// Suppress progress output
        #[arg(short, long)]
        quiet: bool,
    },

    /// Show structural changes for a GitHub PR or git ref
    #[command(group(clap::ArgGroup::new("source").required(true).args(["pr", "since"])))]
    Diff {
        #[command(flatten)]
        opts: IndexOpts,

        /// GitHub PR number to diff against its base branch
        #[arg(long)]
        pr: Option<u64>,

        /// Git ref to diff against (branch, tag, or commit)
        #[arg(long, value_name = "REF")]
        since: Option<String>,

        /// Output format: markdown or json
        #[arg(short, long, default_value = "markdown")]
        format: OutputFormat,
    },

    /// List detected workspace members
    Members {
        /// Root directory
        #[arg(default_value = ".")]
        path: PathBuf,
    },

    /// Generate and maintain a persistent codebase knowledge wiki (requires 'wiki' feature)
    #[cfg(feature = "wiki")]
    Wiki {
        #[command(subcommand)]
        action: WikiAction,

        #[command(flatten)]
        opts: IndexOpts,

        /// LLM model to use (default: auto-detected from provider)
        #[arg(long)]
        model: Option<String>,

        /// Wiki output directory
        #[arg(long)]
        wiki_dir: Option<std::path::PathBuf>,

        /// External command for LLM completions (receives JSON on stdin, returns text on stdout).
        /// Useful for coding agents — the agent can act as the LLM backend.
        /// Also configurable via INDXR_LLM_COMMAND env var.
        #[arg(long)]
        exec: Option<String>,
    },

    /// Initialize indxr configuration files for AI agent integration
    Init {
        /// Root directory to initialize
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Set up for Claude Code (.mcp.json, CLAUDE.md, .claude/settings.json)
        #[arg(long)]
        claude: bool,

        /// Set up for Cursor (.cursor/mcp.json, .cursor/rules/indxr.mdc)
        #[arg(long)]
        cursor: bool,

        /// Set up for Windsurf (.windsurf/mcp.json, .windsurf/rules/indxr.md)
        #[arg(long)]
        windsurf: bool,

        /// Set up for OpenAI Codex CLI (.codex/config.toml, AGENTS.md)
        #[arg(long)]
        codex: bool,

        /// Set up for OpenCode (.opencode/opencode.json, AGENTS.md)
        #[arg(long)]
        opencode: bool,

        /// Set up for all supported agents
        #[arg(long, conflicts_with_all = ["claude", "cursor", "windsurf", "codex", "opencode"])]
        all: bool,

        /// Install to global/user-level config (~/.claude.json, ~/.cursor/, ~/.codeium/, ~/.codex/, ~/.config/opencode/)
        /// so indxr is available for all projects
        #[arg(long)]
        global: bool,

        /// Skip generating INDEX.md
        #[arg(long)]
        no_index: bool,

        /// Skip PreToolUse hooks for Claude Code (.claude/settings.json)
        #[arg(long)]
        no_hooks: bool,

        /// Skip RTK hook setup even if rtk is installed
        #[arg(long)]
        no_rtk: bool,

        /// Overwrite existing files without prompting
        #[arg(long)]
        force: bool,

        /// Skip files larger than N kilobytes (passed to indexer)
        #[arg(long, default_value = "512")]
        max_file_size: u64,
    },
}

#[cfg(feature = "wiki")]
#[derive(Subcommand, Debug)]
pub enum WikiAction {
    /// Generate the wiki from scratch
    Generate {
        /// Maximum tokens per LLM response
        #[arg(long, default_value = "4096")]
        max_response_tokens: usize,

        /// Plan wiki structure without generating pages
        #[arg(long)]
        dry_run: bool,
    },

    /// Update wiki pages affected by recent code changes
    Update {
        /// Git ref to diff against (default: ref stored in wiki manifest)
        #[arg(long, value_name = "REF")]
        since: Option<String>,

        /// Maximum tokens per LLM response
        #[arg(long, default_value = "4096")]
        max_response_tokens: usize,
    },

    /// Show wiki status (page count, staleness, coverage)
    Status,

    /// Compound synthesized knowledge into the wiki
    Compound {
        /// Read synthesis text from file or stdin ("-")
        #[arg(value_name = "FILE")]
        file: String,

        /// Wiki pages that contributed to the synthesis (comma-separated)
        #[arg(long, value_delimiter = ',')]
        source_pages: Vec<String>,

        /// Title for new page if created
        #[arg(long)]
        title: Option<String>,
    },
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum OutputFormat {
    Markdown,
    Json,
    Yaml,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum GraphFormat {
    Dot,
    Mermaid,
    Json,
}

#[derive(Debug, Clone, clap::ValueEnum)]
pub enum GraphLevel {
    File,
    Symbol,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_diff_with_pr() {
        let cli = Cli::parse_from(["indxr", "diff", "--pr", "42"]);
        match cli.command {
            Some(Command::Diff { pr, since, .. }) => {
                assert_eq!(pr, Some(42));
                assert!(since.is_none());
            }
            other => panic!("Expected Diff command, got: {other:?}"),
        }
    }

    #[test]
    fn test_diff_with_since() {
        let cli = Cli::parse_from(["indxr", "diff", "--since", "main"]);
        match cli.command {
            Some(Command::Diff { pr, since, .. }) => {
                assert!(pr.is_none());
                assert_eq!(since.as_deref(), Some("main"));
            }
            other => panic!("Expected Diff command, got: {other:?}"),
        }
    }

    #[test]
    fn test_diff_requires_pr_or_since() {
        let result = Cli::try_parse_from(["indxr", "diff"]);
        assert!(
            result.is_err(),
            "Expected error when neither --pr nor --since is given"
        );
    }

    #[test]
    fn test_diff_rejects_both_pr_and_since() {
        let result = Cli::try_parse_from(["indxr", "diff", "--pr", "42", "--since", "main"]);
        assert!(
            result.is_err(),
            "Expected error when both --pr and --since are given"
        );
    }

    #[test]
    fn test_diff_with_format_json() {
        let cli = Cli::parse_from(["indxr", "diff", "--pr", "10", "-f", "json"]);
        match cli.command {
            Some(Command::Diff { format, pr, .. }) => {
                assert_eq!(pr, Some(10));
                assert!(matches!(format, OutputFormat::Json));
            }
            other => panic!("Expected Diff command, got: {other:?}"),
        }
    }

    #[test]
    fn test_diff_with_custom_path() {
        let cli = Cli::parse_from(["indxr", "diff", "/tmp/project", "--since", "v1.0"]);
        match cli.command {
            Some(Command::Diff { opts, since, .. }) => {
                assert_eq!(opts.path, PathBuf::from("/tmp/project"));
                assert_eq!(since.as_deref(), Some("v1.0"));
            }
            other => panic!("Expected Diff command, got: {other:?}"),
        }
    }
}
