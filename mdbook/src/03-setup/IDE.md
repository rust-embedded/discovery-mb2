# Getting the most out of your IDE

All code in this book assumes that you use a simple terminal to build your code,
run it, and interact with it. It also makes no assumption about your text editor.

However, you may have your favourite IDEs, providing you auto-complete, type annotation,
your preferred shortcuts and much more. This section explains how to get the most out
of your IDE using the code obtained from this book's repo.

# IDE configuration

Below, we explain how to configure your IDE to get the most out of this book.
If your IDE is not listed below, please improve this book by adding a section, so that the next
reader can get the best experience out of it.

## How to build with IntelliJ

When editing the IntelliJ build configuration, here are a few non-default values:
* You should edit the command. When this book tells you to run `cargo embed FLAGS`,
You'll need to replace the default value `run` by the command `embed FLAGS`,
* You should enable "Emulate terminal in output console". Otherwise, your program will fail to print text to a terminal
* You should ensure that the working directory is `microbit/src/N-name`, with `N-name` being the directory of the chapter you
are reading. You can not run from the `src` directory since it contains no cargo file.

## How to use VS Code

Install the [rust-analyzer] extension, then use "File > Open Folder" to open the top-level folder of
this book's source code (the one containing `.vscode` and `mdbook`). Opening just one chapter's
folder will not pick up the settings described here.

The source code already tells Cargo to build for the micro:bit, so there is no target to configure.
However, by default rust-analyzer also checks each program's unit tests. These programs are `no_std`
and cannot be built as tests, so you will see false errors such as ``can't find crate for `test` ``.
To avoid them, edit `.vscode/settings.json` to look like this:

``` json
{
    "rust-analyzer.cargo.features": "all",
    "rust-analyzer.check.allTargets": false,
    "rust-analyzer.check.extraArgs": ["--lib", "--bins", "--examples"]
}
```

The last line keeps the programs in each chapter's `examples` folder checked. If the errors do not
go away, open the Command Palette (`Ctrl+Shift+P`, or `Cmd+Shift+P` on macOS) and choose
"rust-analyzer: Restart server".

To run the commands in this book, open the built-in terminal with "Terminal > New Terminal" and
change to the folder of the chapter you are reading. For example, for this chapter:

``` console
$ cd mdbook/src/03-setup
```

[rust-analyzer]: https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer
