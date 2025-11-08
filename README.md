# 📂 Rust File Reader

Este é meu primeiro projeto em Rust, desenvolvido como prática durante o curso de Rust da Duke University/Coursera.

O objetivo deste projeto é criar uma ferramenta de linha de comando (CLI) capaz de:

- Receber caminhos de arquivos como argumentos
- Abrir e ler arquivos
- Exibir o conteúdo linha por linha no terminal
- Tratar erros de forma adequada (ex.: arquivo inexistente)

---

## 🚀 Como executar o projeto

Certifique-se de ter o Rust e Cargo instalados. Então, no terminal:

```bash
cargo run -- caminho/para/arquivo.txt
```

### 📌 Exemplo (Windows)

```bash
cargo run -- "C:\Users\admin\Documents\exemplo.txt"
```

### 📌 Exemplo (Linux)

```bash
cargo run -- /home/user/documentos/exemplo.txt
```

> Obs: o `--` separa os argumentos do Cargo dos argumentos do programa.

---

## 📁 Estrutura do projeto

```
src/
 └── main.rs
Cargo.toml
```

---

## 🧠 Conceitos praticados

- Argumentos de linha de comando com `env::args()`
- Abertura de arquivos com `File::open()`
- Leitura eficiente com `BufReader`
- Iteração linha a linha com `lines()`
- Tratamento de erros com `match` e `Result`

Este projeto serve como base para construir ferramentas de terminal poderosas em Rust 🦀

---

## 🌟 Próximos passos

Melhorias futuras planejadas:

- Exibir número das linhas
- Contar linhas, palavras e caracteres (estilo `wc`)
- Adicionar suporte a flags e `--help`
- Criar uma versão com a biblioteca `clap` para CLI profissional

---

## 📜 Licença

Este projeto é open-source sob a licença MIT.

---

### 🎯 Objetivo pessoal

Este repositório marca o início da minha jornada com Rust, como parte do meu estudo na Duke University através da plataforma Coursera.

Mais projetos Rust em breve! 🚀💻

