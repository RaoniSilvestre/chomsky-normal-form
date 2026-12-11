# Conversão de GLC para a Forma Normal de Chomsky

Implementação do trabalho prático extra de Linguagens Formais e Autômatos
(DIM0606): leitura de uma Gramática Livre do Contexto, simplificação e
conversão para a Forma Normal de Chomsky (FNC).

## Integrantes

- Raoni Silva
- Thiago Freire
- Gabriel Carvalho
- Heitor Campos
- Francisco Gabriel

## Requisitos

É necessário ter o Rust instalado. A forma recomendada é pelo `rustup`:

<https://rustup.rs>

No Linux/macOS:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Depois, confira se o `cargo` está disponível:

```bash
cargo --version
```

## Execução

```bash
cargo run -- <arquivo_entrada> <arquivo_saida>
```

Exemplo:

```bash
cargo run -- entrada/GLC01.txt saida.txt
```

O programa lê a gramática de `<arquivo_entrada>` e escreve a gramática em FNC
em `<arquivo_saida>`.

## Modo verbose

```bash
cargo run -- --verbose entrada/GLC01.txt saida.txt
```

Com `--verbose`, o programa cria ou sobrescreve o arquivo `chomsky.log` no
diretório atual. O log contém a gramática intermediária após cada etapa da
conversão. Sem `--verbose`, nenhum log é criado.

## Formato de entrada

O arquivo deve seguir o formato abaixo:

```text
Var = {S, A, B}
Alf = {0, 1}
inicial: S
Regras: {
S -> 0SA0 | 1BS1
A -> 111 | lambda
B -> 0
}
```

- `Var` lista as variáveis não terminais.
- `Alf` lista os terminais, cada um com um único caractere.
- `inicial` indica o símbolo inicial.
- `Regras` contém uma variável por linha no formato `X -> α1 | α2 | ...`.
- `lambda` representa a palavra vazia.
- Variáveis podem ser indexadas, como `X_1` e `T_0`.

## Formato de saída

A saída usa o mesmo formato da entrada, podendo ser lida novamente pelo
programa. As produções ficam em uma das formas:

```text
X -> a
X -> YZ
```

Além disso, quando a palavra vazia pertence à linguagem, o símbolo inicial pode
ter a produção `S' -> lambda`.

Se a linguagem gerada for vazia, o programa avisa no terminal e escreve um
arquivo com o conjunto de regras vazio.

## Casos de teste

Os arquivos de teste estão em `entrada/`:

- `GLC01.txt`: produções vazias e inicial anulável.
- `GLC02.txt`: produções vazias e unitárias.
- `GLC03.txt`: produções vazias.
- `GLC04.txt`: produções vazias e unitária.
- `GLC05.txt`: cadeia de produções unitárias.
- `GLC06.txt`: produção vazia.
- `GLC07.txt`: caso maior, com várias variáveis e produções longas.
- `GLC08.txt`: variável anulável transitiva.
- `GLC09.txt`: linguagem vazia.
- `GLC10.txt`: símbolo inicial indexado.

As saídas correspondentes estão em `saidas/`, com o mesmo nome do arquivo de
entrada.

Para gerar uma saída de exemplo:

```bash
cargo run -- entrada/GLC01.txt saida.txt
```

## Testes automatizados

```bash
cargo test
```

Os testes percorrem os arquivos de `entrada/`, simplificam cada gramática,
salvam em arquivo temporário, releem o arquivo e verificam que a simplificação
é idempotente.

## Estrutura do projeto

- `src/grammar.rs`: definição da gramática e de seus componentes.
- `src/parser.rs`: leitura e validação da entrada.
- `src/simplification.rs`: eliminação de produções vazias, unitárias e símbolos inúteis.
- `src/fnc.rs`: conversão para a Forma Normal de Chomsky.
- `src/logger.rs`: modo verbose e escrita do log.
- `src/main.rs`: interface de linha de comando e escrita da saída.

## Limitações

- As variáveis criadas pela FNC usam a forma `X_N`. Se a entrada já usar esses
  nomes, pode haver colisão.
- A etapa opcional de unificação de variáveis com produções idênticas não é
  aplicada ao símbolo inicial; podem sobrar variáveis equivalentes a ele.
- O parser implementa as validações principais, mas não cobre todos os casos de
  erro do enunciado, como linhas em branco, interseção entre `Var` e `Alf`,
  terminal `_` e lado direito vazio sem `lambda`.
- O programa não verifica formalmente a equivalência semântica entre a
  gramática de entrada e a saída; ele aplica os algoritmos de conversão.

## Uso de inteligência artificial

O código foi desenvolvido pela equipe. A documentação foi elaborada com auxílio
de inteligência artificial, mas foi totalmente revisada pelos integrantes.
