#set page(margin: 2cm)
#set text(font: "New Computer Modern", size: 11pt)
#set heading(numbering: "1.")
#set par(justify: true)

#align(center)[
  #text(size: 16pt, weight: "bold")[Conversão de GLC para a Forma Normal de Chomsky]

  #v(0.2em)
  Linguagens Formais e Autômatos --- DIM0606
  #v(0.2em)
  Relatório do trabalho prático extra --- unidade II

  #v(0.8em)
  Integrantes: Raoni Silva, Thiago Freire, Gabriel Carvalho, Heitor Campos, Francisco Gabriel

]

#v(1em)

= Objetivo

O programa recebe um arquivo de texto com uma gramática livre do contexto
$G$ e produz um arquivo com uma gramática $G'$ tal que $L(G') = L(G)$ e
$G'$ está na Forma Normal de Chomsky. O trabalho também implementa o modo
`--verbose`, que registra em `chomsky.log` a gramática intermediária após
cada etapa da conversão.

= Organização do código

O projeto foi dividido em módulos que acompanham as etapas do algoritmo:

#table(
  columns: (auto, 1fr),
  inset: 6pt,
  align: (left, left),
  [Módulo], [Responsabilidade],
  [`grammar`], [Definição da gramática e de seus componentes.],
  [`parser`], [Leitura e validação do arquivo de entrada.],
  [`simplification`], [Eliminação de produções vazias, unitárias e símbolos inúteis.],
  [`fnc`], [Conversão para a Forma Normal de Chomsky.],
  [`logger`], [Modo verboso e escrita do arquivo de log.],
  [`main`], [Interface de linha de comando e escrita da saída.],
)

= Estruturas de dados

A representação da gramática foi dividida em estruturas simples:

- *Variável*: identificada por uma letra maiúscula e, opcionalmente, um
  índice numérico separado por `_`, como `S`, `A`, `X_1` e `T_0`. O índice
  permite criar quantas variáveis novas forem necessárias sem conflito com as
  existentes.
- *Terminal*: um único caractere do alfabeto, armazenado separadamente das
  variáveis.
- *Símbolo*: um valor que pode representar uma variável ou um terminal. Isso
  permite armazenar as sequências mistas que aparecem no lado direito das
  produções.
- *Produção*: um vetor de símbolos. A palavra vazia é tratada como um caso
  especial, para distinguir `lambda` de um vetor vazio acidental.
- *Gramática*: reúne o símbolo inicial, um vetor de variáveis, um vetor de
  letras do alfabeto, um hashmap que associa cada variável à sua lista de
  produções e uma indicação booleana de que a palavra vazia pertence à
  linguagem.

Durante a simplificação, a representação muda de forma controlada: antes da
eliminação de produções vazias, uma produção pode ser `lambda`; depois dessa
etapa, todas as produções são vetores de símbolos e a informação sobre a
palavra vazia fica apenas na indicação guardada pela gramática.

= Leitura e escrita

O parser lê exatamente o formato do enunciado:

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

Durante a leitura são validadas as variáveis e os terminais usados nas regras.
O parser aceita variáveis indexadas (`X_1`, `T_0`) tanto em `Var` quanto em
`inicial`. A escrita reutiliza o mesmo formato, de modo que a saída pode ser
lida novamente pelo programa.

= Simplificação

A simplificação segue a ordem pedida no enunciado.

== Produções vazias

Primeiro é calculado o conjunto de variáveis anuláveis por ponto fixo:
uma variável é anulável se possui produção `lambda` ou se todas as variáveis
de alguma produção são anuláveis. Isso cobre casos transitivos como
`S -> AB`, `A -> B`, `B -> lambda`.

Se o símbolo inicial for anulável e aparecer do lado direito de alguma regra,
é criado um novo inicial $S'$, com as produções `S' -> S` e `S' -> lambda`.
Assim o inicial final não aparece no lado direito de nenhuma regra. Se o inicial já não aparece
à direita, ele próprio é mantido como inicial.

Para cada variável anulável, são geradas todas as variantes de cada produção
removendo combinações de ocorrências dessa variável. As produções `lambda`
são removidas e a flag registra que a linguagem contém a
palavra vazia.

== Produções unitárias

É montado um grafo de produções unitárias `X -> Y`. Para cada variável, uma
DFS calcula o fecho transitivo. Depois, as produções unitárias são removidas
e as produções não unitárias dos destinos são copiadas para a origem.

== Símbolos inúteis

As variáveis produtivas são calculadas por ponto fixo. O inicial é semeado
como produtivo apenas quando a linguagem contém `lambda`. Em seguida, uma
busca a partir do inicial remove as variáveis inalcançáveis. Se o inicial não
for produtivo, a linguagem é vazia: as regras são zeradas e o programa avisa
o usuário.

Por fim, uma etapa de normalização ordena e remove produções duplicadas,
garantindo saída determinística.

= Forma Normal de Chomsky

A conversão tem três etapas:

1. Em produções com dois ou mais símbolos, cada terminal é substituído por
  uma variável nova `X_N`, com a regra `X_N -> terminal`.
2. Produções com mais de dois símbolos são quebradas da direita para a
  esquerda: os dois últimos símbolos viram uma nova variável `X_N`, e essa
  variável volta para o fim da produção. O processo repete até restarem dois
  símbolos.
3. Variáveis com conjuntos de produções idênticos são unificadas. O símbolo
  inicial é preservado separadamente para não voltar a aparecer no lado
  direito de nenhuma regra.

O resultado contém apenas produções `X -> a` e `X -> YZ`, além de,
eventualmente, `S' -> lambda`.

= Modo verboso

A opção `--verbose` cria ou trunca o arquivo `chomsky.log`. Quando ativada,
uma referência global para esse arquivo é armazenada. Antes de cada registro,
o programa verifica se essa referência existe: se existir, a gramática
intermediária da etapa é escrita no log com um título; se não existir, nada
é feito. Assim, o custo do modo verboso só existe quando ele é solicitado.

= Limitações

- Variáveis criadas pela FNC usam a forma `X_N`. Se a entrada já usar esses
  nomes, pode haver colisão; isso é uma limitação conhecida.
- Na conversão para FNC, a etapa opcional de unificação de variáveis com
  produções idênticas é aplicada a todas as variáveis, exceto ao símbolo
  inicial. Com isso, podem sobrar variáveis cujas produções são equivalentes
  às do inicial.
- O parser implementa as validações principais, mas não cobre todos os casos
  de erro do enunciado, como linhas em branco, interseção entre `Var` e `Alf`,
  terminal `_` e lado direito vazio sem `lambda`.

= Uso de inteligência artificial

O código foi desenvolvido pela equipe. A documentação foi elaborada com
auxílio de inteligência artificial, mas foi totalmente revisada pelos
integrantes.
