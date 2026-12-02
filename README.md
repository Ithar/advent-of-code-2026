## Advent of Code 2026 in Rust 🦀
Programming in Rust and using AI to validate; *validate only promise*.

## Why do this to yourself
This year I decided to learn Rust, because apparently I like it when the compiler shouts at me.

Rust has been gaining traction, and I've been meaning to take it a little more seriously. 
So what better way than 25 days of puzzles, a borrow checker, and a deadline?

### What to expect
- Solutions written in Rust by a HUMAN
- Questionable design decisions, just get it done mentality 
- Plenty of `.clone()` calls which I won't be proud of

And as ever, if it compiles, ship it. 🎄

### Why Rust

- **C/C++:** Memory is managed manually with `malloc` and `free`; using a pointer after freeing it causes undefined behavior Rust not the case.
- **Garbage-collected languages:** The garbage collector reclaims unused memory, Rust has a different approach.

![why_rust.png](images/why_rust.png)

### Features
- Human code vs the machine 
- Validate the solution using the same project spec in 
  - ChatGPT
  - Gemini
  - Claude
  - Perplexity
  - Kimi

## Application Stack

| Component                   | Stack                      | Version |
|-----------------------------|----------------------------|---------|
| *Language*                  | Rust                     | 0.0.0   |
| *Package Manager*           | Cargo                         | 0.0.0   |

#### Default branch
`main`

#### Install Setup
```shell
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
-- rustup self uninstall
```

### Application Run
```shell
rustc main.rs
./main
```



### LLM Evaluation Matrix

| LLM                    | Stars  |
|------------------------|-----------------------|
| *ChatGPT*             |  |
| *Calude*      | *    |
| *Gemini*      |     |
| *Perplexity*      |     |
| *Kimi K3*      |     |

