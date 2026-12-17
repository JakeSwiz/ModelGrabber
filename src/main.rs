// Allowing people to hoard AI models in masses due to possibility of an "AI regulation" lol

// main -> CLI and job scheduling.
mod archive;
mod download;

use anyhow::{Result, bail};
use clap::Parser;
use futures::{StreamExt, stream};
use hf_hub::HFClient;
use std::{num::NonZeroUsize, path::PathBuf, sync::Arc};
use tokio::sync::Semaphore;

fn print_banner() {
    println!(
        r#"
    __  ___          __     __ ______          __    __
   /  |/  /___  ____/ /__  / // ____/________ _/ /_  / /_  ___  _____
  / /|_/ / __ \/ __  / _ \/ // / __/ ___/ __ `/ __ \/ __ \/ _ \/ ___/
 / /  / / /_/ / /_/ /  __/ // /_/ / /  / /_/ / /_/ / /_/ /  __/ /
/_/  /_/\____/\__,_/\___/_/ \____/_/   \__,_/_.___/_.___/\___/_/

    Developed by Swiz Security // Grab all the models // Render AI regulation USELESS
"#
    );
}

fn print_sponge() {
    println!(
        r#"
              ___
             /   `.
            /  .   \
           |   |    \
           |  -+-    |
            \ \|/   /
             \_____/
          ____\___/_________________
      ___/  o  \___/   O     o     /|
     /____________________________/ |
    |   \ | /           \ | /    | O|
    |   _____           _____    |  |
    |  /     \         /     \   | o|
    | |  (O)  |       |   (O) |  |  |       /\
    |  \_____/         \_____/   | O|  __  /  |
    |    /                       |  | /  \/   |
    | __/    /              . .  |  |/   /   /|
    |/      /                    | o|\__/   / /
    |\_____/       ________      |  |  /   / /
    |            /'        `\    |  | /___/_/
    |          /'     ______/    | O|    /
    |        /'  ____/           |  |___/
    |      /'___/                | / /
    |     /______________________|/ /
     \   /_________________________/
      \ /   |____|         |____|
       V      / /            | |
             /_/             | |
            / /              \_\
        ___/ /                \ \___
       (______)                (____)

       "wErE gOnNa ReGuLaTe Ai"
    "#
    );
}

#[derive(Debug, Parser)]
#[command(
    name = "ModelGrabber",
    version,
    author = "Jake Swiz",
    about = "Grab all the models you want and cold store them before you can't anymore.",
    long_about = "Download models directly from Hugging Face. They can try to regulate AI all they want. We can rip all the models we want and cold store them. Fuck The System."
)]
pub(crate) struct Args {
    /// Model IDs in owner/model[@revision] format. Defaults to main.
    #[arg(required = true, value_name = "MODEL")]
    models: Vec<String>,
    /// Output archive directory.
    #[arg(long, default_value = "models")]
    output: PathBuf,
    //Hugging face cache directory for downloaded files.
    //Defaults to HF_HUB_CACHE then $HF_HOME/hub, then .cache/huggingface/hub.
    #[arg(long, value_name = "DIR")]
    cache_dir: Option<PathBuf>,
    /// Max active model jobs, including compression.
    #[arg(long, default_value = "2")]
    jobs: NonZeroUsize,
    /// Max concurrent file downloads across all models.
    #[arg(long, default_value = "8")]
    download_workers: NonZeroUsize,
    /// Max archives being compressed at once.
    #[arg(long, default_value = "1")]
    compression_jobs: NonZeroUsize,
    /// Zstd worker threads per archive (0 = single-threaded).
    #[arg(long, default_value_t = 8, value_parser = clap::value_parser!(u32).range(0..=64))]
    compression_threads: u32,
    /// Zstandard compression level.
    #[arg(long, default_value_t = 3, value_parser = clap::value_parser!(i32).range(1..=19))]
    level: i32,
    /// Include matching paths. Repeat this flag to add patterns.
    #[arg(long, value_name = "GLOB")]
    include: Vec<String>,
    /// Exclude matching paths, even if an include pattern matches.
    #[arg(long, value_name = "GLOB")]
    exclude: Vec<String>,
    /// List the selected files and output path without downloading them.
    #[arg(long)]
    plan: bool,
    /// Skip existing archives without checking their contents.
    #[arg(long)]
    skip_existing: bool,
}

// macro to create the Tokio runtime and runs the async main function on it.
#[tokio::main]
async fn main() -> Result<()> {
    // cool ahh banner
    print_banner();

    print_sponge();

    // Arc lets the jobs share these values instead of copying the underlying data.
    let args = Arc::new(Args::parse());
    let mut builder = HFClient::builder();
    if let Some(dir) = &args.cache_dir{
        builder = builder.cache_dir(dir);
    }
    let client = builder.build()?;
    // Separate limits for network I/O and compression. One model can download
    // while another uses the CPU to compress its files.
    let network = Arc::new(Semaphore::new(args.download_workers.get()));
    let compression = Arc::new(Semaphore::new(args.compression_jobs.get()));

    // Check model ID and filter up front so bad input fails before a download starts.
    let mut targets = args
        .models
        .iter()
        .map(|id| download::Target::parse(id))
        .collect::<Result<Vec<_>>>()?;
    // No reason to process the exact same model/revision twice in one run.
    targets.sort();
    targets.dedup();
    let filters = Arc::new(download::Filters::new(&args.include, &args.exclude)?);

    let mut tasks = stream::iter(targets)
        .map(|target| {
            // Clone the SDK client handle and the Arc pointers for this job.
            let client = client.clone();
            let args = Arc::clone(&args);
            let network = Arc::clone(&network);
            let compression = Arc::clone(&compression);
            let filters = Arc::clone(&filters);
            // Move these handles into the future so it owns them across await points.
            async move {
                let label = target.label();
                let result =
                    download::run(client, target, args, filters, network, compression).await;
                (label, result)
            }
        })
        .buffer_unordered(args.jobs.get());

    // A failed model should not kill the other jobs. Finish the queue and
    // return a nonzero exit status if anything failed.
    let mut failures = 0;
    while let Some((label, result)) = tasks.next().await {
        if let Err(error) = result {
            eprintln!("[ERROR] {label}: {error:#}");
            failures += 1;
        }
    }
    if failures != 0 {
        bail!("{failures} model job(s) failed");
    }
    Ok(())
}
