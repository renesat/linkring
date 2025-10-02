use anyhow::Result;
use clap::builder::ArgPredicate;
use clap::{ArgGroup, Args, CommandFactory, Parser, Subcommand, ValueEnum, ValueHint};
use colored_json::to_colored_json_auto;
use crossterm::style::Stylize;
use iocraft::ElementExt;
use serde::Serialize;
use url::Url;

use linkring::{
    Bookmark, BookmarkRequest, BookmarksRequest, LinkdingClient, Tag, TagRequest, TagsRequest,
};

#[derive(Clone, Serialize)]
struct PrettyTag(Tag);

impl From<Tag> for PrettyTag {
    fn from(tag: Tag) -> Self {
        PrettyTag(tag)
    }
}

#[derive(ValueEnum, Clone, Default, Debug)]
enum OutputFormat {
    #[default]
    Human,
    Json,
    FlattenJson,
    Csv,
}

trait ToOutput: Serialize {
    fn to_human_format(&self) -> Result<String>;
    fn to_csv_format(&self) -> Result<String>;
    fn to_json_format(&self) -> Result<String> {
        Ok(to_colored_json_auto(&self)?)
    }
    fn to_flatten_json_format(&self) -> Result<String> {
        Ok(serde_json::to_string(self)?)
    }
    fn to_format(&self, format: OutputFormat) -> Result<String> {
        match format {
            OutputFormat::Human => self.to_human_format(),
            OutputFormat::Json => self.to_json_format(),
            OutputFormat::FlattenJson => self.to_flatten_json_format(),
            OutputFormat::Csv => self.to_csv_format(),
        }
    }
}

impl ToOutput for Bookmark {
    fn to_human_format(&self) -> Result<String> {
        let title = self.some_title().unwrap_or(self.url.to_string());
        let description = self.some_description().unwrap_or("-".to_string());
        let notes = self.notes.clone().unwrap_or("-".to_string());
        let (width, _) = crossterm::terminal::size()?;
        let formated_description = iocraft::prelude::element! {
            iocraft::prelude::View(
                border_style: iocraft::prelude::BorderStyle::None,
                max_width: width,
                padding_left: iocraft::prelude::Padding::Length(2),
                padding_right: iocraft::prelude::Padding::Length(2),
            ) {
                iocraft::prelude::Text(content: format!("{} {}", "Description:".to_string().magenta(), description))
            }
        }.to_string();
        let formated_notes = iocraft::prelude::element! {
            iocraft::prelude::View(
                border_style: iocraft::prelude::BorderStyle::None,
                max_width: width,
                padding_left: iocraft::prelude::Padding::Length(2),
                padding_right: iocraft::prelude::Padding::Length(2),
            ) {
                iocraft::prelude::Text(content: format!("{} {}", "Notes:".to_string().magenta(), notes))
            }
        }.to_string();
        Ok(format!(
            "{} {}\n  {} {}\n  {} {}\n{}{}",
            format!(
                "(ID: {}{}{})",
                self.id,
                if self.is_archived { ",📦" } else { "" },
                if self.unread { ",📕" } else { ",📖" }
            )
            .green()
            .bold(),
            title.clone().bold().blue(),
            "Url:".to_string().magenta(),
            self.url,
            "Tags:".to_string().magenta(),
            self.tag_names.join(" "),
            formated_description,
            formated_notes,
        ))
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

impl ToOutput for Vec<Bookmark> {
    fn to_human_format(&self) -> Result<String> {
        Ok(self
            .iter()
            .map(|x| x.to_human_format())
            .collect::<Result<Vec<String>>>()?
            .join("\n"))
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

impl ToOutput for PrettyTag {
    fn to_human_format(&self) -> Result<String> {
        Ok(self.0.name.clone())
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

impl ToOutput for Vec<PrettyTag> {
    fn to_human_format(&self) -> Result<String> {
        Ok(self
            .iter()
            .map(|x| x.to_human_format())
            .collect::<Result<Vec<String>>>()?
            .join("\n"))
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

impl ToOutput for Tag {
    fn to_human_format(&self) -> Result<String> {
        Ok(format!(
            "{} {}:\n  {} {}",
            format!("(ID: {})", self.id).green().bold(),
            self.name.clone().bold().blue(),
            "Add Date:".to_string().magenta(),
            self.date_added,
        ))
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

impl ToOutput for Vec<Tag> {
    fn to_human_format(&self) -> Result<String> {
        Ok(self
            .iter()
            .map(|x| x.to_human_format())
            .collect::<Result<Vec<String>>>()?
            .join("\n"))
    }
    fn to_csv_format(&self) -> Result<String> {
        todo!()
    }
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(short='H', long, env = "LINKDING_HOST", global = true, hide_env_values = true, value_hint = ValueHint::Url)]
    host: Option<Url>,

    #[arg(long, env = "LINKDING_TOKEN", global = true, hide_env_values = true)]
    token: Option<String>,

    #[arg(short, long, global = true, default_value_t)]
    verbose: bool,

    #[arg(short = 'F', long, global = true, default_value_t, value_enum)]
    output_format: OutputFormat,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Add new bookmark
    Add(AddArgs),

    /// Delete bookmark
    Delete(DeleteArgs),

    /// Archive bookmark
    Archive(ArchiveArgs),

    /// Unarchive bookmark
    Unarchive(UnarchiveArgs),

    /// Add new tag
    AddTag(AddTagArgs),

    /// Get list of tags
    Tags(TagsArgs),

    /// Get list of bookmarks
    Bookmarks(BookmarksArgs),

    /// Compeletion for your favorite shell
    Completion(CompletionArgs),
}

#[derive(Args, Debug)]
#[clap(
    group(
        ArgGroup::new("input")
            .args(&["id", "url"])
            .required(true)
            .multiple(false)
    )
)]
struct UnarchiveArgs {
    /// Bookmark id
    id: Option<u64>,

    /// Bookmark url
    url: Option<Url>,
}

#[derive(Args, Debug)]
#[clap(
    group(
        ArgGroup::new("input")
            .args(&["id", "url"])
            .required(true)
            .multiple(false)
    )
)]
struct ArchiveArgs {
    /// Bookmark id
    id: Option<u64>,

    /// Bookmark url
    url: Option<Url>,
}

#[derive(Args, Debug)]
#[clap(
    group(
        ArgGroup::new("input")
            .args(&["id", "url"])
            .required(true)
            .multiple(false)
    )
)]
struct DeleteArgs {
    /// Bookmark id
    id: Option<u64>,

    /// Bookmark url
    url: Option<Url>,
}

#[derive(Args, Debug)]
struct AddTagArgs {
    #[arg(short, long, default_value = "false")]
    simple: bool,

    name: String,
}

#[derive(Args, Debug)]
struct AddArgs {
    url: Url,

    #[arg(short, long)]
    title: Option<String>,

    #[arg(short, long)]
    description: Option<String>,

    #[arg(short, long)]
    notes: Option<String>,

    #[arg(short, long)]
    is_archived: bool,

    #[arg(short, long)]
    unread: bool,

    #[arg(short, long)]
    shared: bool,

    #[arg(short = 'T', long)]
    tag_names: Option<Vec<String>>,
}

#[derive(Args, Debug)]
struct CompletionArgs {
    shell: clap_complete::Shell,
}

#[derive(Args, Debug)]
struct TagsArgs {
    #[arg(short, long, default_value = "false")]
    simple: bool,

    #[arg(short, long)]
    limit: Option<u64>,

    #[arg(short, long)]
    offset: Option<u64>,

    #[arg(
            short,
            long,
            conflicts_with_all = ["limit", "offset"]
        )]
    all: bool,
}

#[derive(Args, Debug)]
struct BookmarksArgs {
    #[arg(short, long)]
    query: Option<String>,

    #[arg(
        short,
        long,
        default_value_if("all", ArgPredicate::IsPresent, None),
        default_value = "100"
    )]
    limit: Option<u64>,

    #[arg(short, long)]
    offset: Option<u64>,

    #[arg(
            short,
            long,
            conflicts_with_all = ["limit", "offset"]
        )]
    all: bool,

    #[arg(short = 'A', long)]
    archived: bool,
}

async fn choice_bookmark_id(
    client: &LinkdingClient,
    id: Option<u64>,
    url: Option<Url>,
) -> Result<u64> {
    Ok(match (id, url) {
        (Some(id), None) => id,
        (None, Some(url)) => {
            let check = client.bookmark_check(url.clone()).await?;
            if let Some(bookmark) = check.bookmark {
                bookmark.id
            } else {
                println!(
                    "{}: {}",
                    "Fail to find bookmark by url".to_string().red(),
                    url.to_string().magenta()
                );
                std::process::exit(1);
            }
        }
        _ => unreachable!(),
    })
}

fn create_client(cli: &Cli) -> Result<LinkdingClient> {
    Ok(LinkdingClient::new(
        cli.host.clone().expect("Not Found URL"),
        cli.token.clone().expect("Not Found Token").to_string(),
    ))
}

async fn archive_bookmark(cli: &Cli, args: &ArchiveArgs) -> Result<()> {
    let client = create_client(cli)?;
    let id = choice_bookmark_id(&client, args.id, args.url.clone()).await?;
    client.archive_bookmark(id).await?;
    let bookmark = client.bookmark(id).await?;
    println!("{}", bookmark.to_format(cli.output_format.clone())?);
    Ok(())
}

async fn unarchive_bookmark(cli: &Cli, args: &UnarchiveArgs) -> Result<()> {
    let client = create_client(cli)?;
    let id = choice_bookmark_id(&client, args.id, args.url.clone()).await?;
    client.unarchive_bookmark(id).await?;
    let bookmark = client.bookmark(id).await?;
    println!("{}", bookmark.to_format(cli.output_format.clone())?);
    Ok(())
}

async fn delete_bookmark(cli: &Cli, args: &DeleteArgs) -> Result<()> {
    let client = create_client(cli)?;
    let id = choice_bookmark_id(&client, args.id, args.url.clone()).await?;
    let bookmark = client.bookmark(id).await?;
    client.delete_bookmark(id).await?;
    println!("{}", bookmark.to_format(cli.output_format.clone())?);
    Ok(())
}

async fn add_bookmark(cli: &Cli, args: &AddArgs) -> Result<()> {
    let client = create_client(cli)?;
    let req = BookmarkRequest {
        url: Some(args.url.clone()),
        title: args.title.clone(),
        description: args.description.clone(),
        notes: args.notes.clone(),
        is_archived: Some(args.is_archived),
        unread: Some(args.unread),
        shared: Some(args.shared),
        tag_names: args.tag_names.clone(),
    };
    let bookmark = client.create_bookmark(req).await?;
    println!("{}", bookmark.to_format(cli.output_format.clone())?);
    Ok(())
}

async fn get_bookmarks(cli: &Cli, args: &BookmarksArgs) -> Result<()> {
    let client = create_client(cli)?;
    let bookmarks = match (args.all, args.archived) {
        (true, true) => {
            client
                .all_archived(BookmarksRequest {
                    query: args.query.clone(),
                    ..Default::default()
                })
                .await?
        }
        (true, false) => {
            client
                .all_bookmarks(BookmarksRequest {
                    query: args.query.clone(),
                    ..Default::default()
                })
                .await?
        }
        (false, false) => {
            client
                .bookmarks(BookmarksRequest {
                    query: args.query.clone(),
                    limit: args.limit,
                    offset: args.offset,
                })
                .await?
                .results
        }
        (false, true) => {
            client
                .archived(BookmarksRequest {
                    query: args.query.clone(),
                    limit: args.limit,
                    offset: args.offset,
                })
                .await?
                .results
        }
    };
    println!("{}", bookmarks.to_format(cli.output_format.clone())?);
    Ok(())
}

async fn add_tag(cli: &Cli, args: &AddTagArgs) -> Result<()> {
    let client = create_client(cli)?;
    let tag = client
        .create_tag(TagRequest {
            name: args.name.clone(),
        })
        .await?;
    if args.simple {
        println!(
            "{}",
            PrettyTag::from(tag).to_format(cli.output_format.clone())?
        );
    } else {
        println!("{}", tag.to_format(cli.output_format.clone())?);
    }
    Ok(())
}

async fn get_tags(cli: &Cli, args: &TagsArgs) -> Result<()> {
    let client = create_client(cli)?;
    let tags = if args.all {
        client.all_tags(Default::default()).await?
    } else {
        client
            .tags(TagsRequest {
                limit: args.limit,
                offset: args.offset,
            })
            .await?
            .results
    };
    if args.simple {
        println!(
            "{}",
            tags.into_iter()
                .map(PrettyTag::from)
                .collect::<Vec<_>>()
                .to_format(cli.output_format.clone())?
        );
    } else {
        println!("{}", tags.to_format(cli.output_format.clone())?);
    }
    Ok(())
}

async fn completion(_cli: &Cli, args: &CompletionArgs) -> Result<()> {
    let mut cmd = Cli::command();
    let cmd_name: String = cmd.get_name().into();
    clap_complete::generate(args.shell, &mut cmd, cmd_name, &mut std::io::stdout());
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match &cli.command {
        Commands::Archive(args) => archive_bookmark(&cli, args).await?,
        Commands::Unarchive(args) => unarchive_bookmark(&cli, args).await?,
        Commands::Delete(args) => delete_bookmark(&cli, args).await?,
        Commands::Add(args) => add_bookmark(&cli, args).await?,
        Commands::Bookmarks(args) => get_bookmarks(&cli, args).await?,
        Commands::AddTag(args) => add_tag(&cli, args).await?,
        Commands::Tags(args) => get_tags(&cli, args).await?,
        Commands::Completion(args) => completion(&cli, args).await?,
    };
    Ok(())
}
