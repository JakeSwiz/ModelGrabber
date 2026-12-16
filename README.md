# Gotta Grab em' All!

```
    __  ___          __     __ ______          __    __
   /  |/  /___  ____/ /__  / // ____/________ _/ /_  / /_  ___  _____
  / /|_/ / __ \/ __  / _ \/ // / __/ ___/ __ `/ __ \/ __ \/ _ \/ ___/
 / /  / / /_/ / /_/ /  __/ // /_/ / /  / /_/ / /_/ / /_/ /  __/ /
/_/  /_/\____/\__,_/\___/_/ \____/_/   \__,_/_.___/_.___/\___/_/

    Developed by Swiz Security // Grab all the models // Render AI regulation USELESS
```
## Installation

If you don't have Rust installed (macOS/Linux):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Windows users can install Rust from [rustup.rs](https://rustup.rs/).

Clone and install ModelGrabber:

```bash
git clone https://github.com/JakeSwiz/ModelGrabber.git
cd ModelGrabber
cargo install --path .
```

## Gated models

Some models (Llama, Gemma, ...) require you to accept their license on the
model's Hugging Face page first. Then create an access token in your Hugging
Face settings and pass it through `HF_TOKEN`:

```bash
export HF_TOKEN=hf_...
```

## Usage

Download and compress a model:

```bash
modelgrabber owner/model
```

Test with a small model:

```bash
modelgrabber peft-internal-testing/tiny-random-gpt2
```

Download multiple models simultaneously:

```bash
modelgrabber owner/model1 owner/model2 --jobs 2
```

Download multiple models sequentially:

```bash
modelgrabber owner/model1 owner/model2 --jobs 1
```

Specify an output directory:

```bash
modelgrabber owner/model --output ./downloads
```

Specify a compression level:

```bash
modelgrabber owner/model --level 9
```

Preview files without downloading:

```bash
modelgrabber owner/model --plan
```

Compare the total size it prints with your free disk space (`df -h`) before a
large download.

View all available options:

```bash
modelgrabber --help
```

## Decompression

Install Zstandard if needed (macOS):

```bash
brew install zstd
```

Extract the compressed model:

```bash
zstd -dc model.tar.zst | tar -xf -
```

## Updating

```bash
git pull
cargo install --path . --force
```

## Uninstall

```bash
cargo uninstall modelgrabber
```

## License

ModelGrabber is licensed under the [MIT License](LICENSE).
