## image-process

A CLI utility to convert & compress images to uniform output.


### Usage

```
Usage: image-process [OPTIONS]

Options:
  -b, --base-path <BASE_PATH>  [default: .]
  -d, --disable-compress       
  -s, --size <SIZE>            [default: 1920,1080]
  -h, --help                   Print help
  -V, --version                Print version
```


### Usage

```bash
# compile binary.
$ cargo build --release

# run.
$ ./target/release/image-process
```
