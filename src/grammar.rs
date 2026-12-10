use anyhow::{Context, bail};
use std::{collections::HashMap, fmt};

#[derive(PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
pub struct Variable {
    c: char,
    i: usize,
}

#[derive(PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
pub struct Letter {
    c: char,
}

#[derive(PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
pub enum Symbol {
    Var(Variable),
    Letter(Letter),
}

#[derive(PartialEq, Eq, PartialOrd, Ord)]
pub enum ProductionWithLambda {
    Production(Vec<Symbol>),
    Lambda,
}

pub type Production = Vec<Symbol>;

#[derive(Debug, PartialEq)]
pub struct Glc<T> {
    pub initial: Variable,
    pub variables: Vec<Variable>,
    pub alphabeth: Vec<Letter>,
    pub rules: HashMap<Variable, Vec<T>>,
    pub generates_lambda: bool,
}

impl Variable {
    pub fn new(c: char, i: usize) -> Self {
        Self { c, i }
    }
}

impl TryFrom<&str> for Variable {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut chars = value.trim().chars();
        match (chars.next(), chars.next()) {
            (Some(c), None) => Variable::try_from(c),
            (Some(c), Some('_')) => {
                let rest = chars.as_str();
                if rest.is_empty() {
                    bail!("Index of variable not found in '{value}'");
                }

                let i: usize = rest
                    .parse()
                    .with_context(|| format!("Invalid variable index in '{value}'"))?;

                let mut v = Variable::try_from(c)?;
                v.i = i;
                Ok(v)
            }
            _ => bail!("Variable should have only one character. {value}"),
        }
    }
}

impl TryFrom<char> for Variable {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        if !value.is_uppercase() {
            bail!("Char {value} is not lowercase.")
        }

        Ok(Variable { c: value, i: 0 })
    }
}

impl TryFrom<char> for Letter {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        if value.is_uppercase() {
            bail!("Letter should be lowercase, found {value}")
        }

        Ok(Letter { c: value })
    }
}

impl TryFrom<char> for Symbol {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        let derivation = if value.is_uppercase() {
            Symbol::Var(Variable::try_from(value)?)
        } else {
            Symbol::Letter(Letter::try_from(value)?)
        };

        Ok(derivation)
    }
}

impl fmt::Display for ProductionWithLambda {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProductionWithLambda::Lambda => write!(f, "lambda"),
            ProductionWithLambda::Production(symbols) => {
                for symbol in symbols {
                    write!(f, "{symbol}")?;
                }
                Ok(())
            }
        }
    }
}

impl fmt::Display for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Symbol::Var(v) => write!(f, "{v}"),
            Symbol::Letter(l) => write!(f, "{l}"),
        }
    }
}

impl fmt::Display for Letter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.c)
    }
}

impl fmt::Display for Variable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.i == 0 {
            write!(f, "{}", self.c)
        } else {
            write!(f, "{}_{}", self.c, self.i)
        }
    }
}

pub trait DisplayProd {
    fn fmt_prod(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result;
    fn is_lambda(&self) -> bool {
        false
    }
}

impl DisplayProd for Production {
    fn fmt_prod(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for symbol in self {
            write!(f, "{symbol}")?;
        }
        Ok(())
    }
}

impl DisplayProd for ProductionWithLambda {
    fn fmt_prod(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ProductionWithLambda::Lambda => write!(f, "lambda"),
            ProductionWithLambda::Production(p) => p.fmt_prod(f),
        }
    }

    fn is_lambda(&self) -> bool {
        matches!(self, ProductionWithLambda::Lambda)
    }
}

impl<T: DisplayProd> fmt::Display for Glc<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Var = {{")?;
        for (i, v) in self.variables.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{v}")?;
        }
        writeln!(f, "}}")?;

        write!(f, "Alf = {{")?;
        for (i, a) in self.alphabeth.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{a}")?;
        }
        writeln!(f, "}}")?;

        writeln!(f, "inicial:   {}", self.initial)?;
        writeln!(f, "Regras: {{")?;

        let mut entries: Vec<_> = self.rules.iter().collect();
        entries.sort_by_key(|(var, _)| *var);

        for (var, prods) in entries {
            write!(f, "  {var} -> ")?;
            for (i, prod) in prods.iter().enumerate() {
                if i > 0 {
                    write!(f, " | ")?;
                }
                prod.fmt_prod(f)?;
            }

            if *var == self.initial && self.generates_lambda && !prods.iter().any(|p| p.is_lambda())
            {
                if !prods.is_empty() {
                    write!(f, " | ")?;
                }
                write!(f, "lambda")?;
            }

            writeln!(f)?;
        }

        write!(f, "}}")
    }
}

impl TryFrom<Glc<ProductionWithLambda>> for Glc<Production> {
    type Error = anyhow::Error;

    fn try_from(value: Glc<ProductionWithLambda>) -> Result<Self, Self::Error> {
        let rules: HashMap<Variable, Vec<Production>> = value
            .rules
            .into_iter()
            .map(|(k, v)| {
                let productions: Vec<Production> = v
                    .into_iter()
                    .map(|pil| {
                        if let ProductionWithLambda::Production(p) = pil {
                            Ok(p)
                        } else {
                            bail!("Tried to parse a production with lambda to a production, with lambdas among the productions")
                        }
                    })
                    .collect::<Result<_, _>>()?;

                Ok((k, productions))
            })
            .collect::<Result<_, anyhow::Error>>()?;

        Ok(Glc {
            rules,
            variables: value.variables,
            alphabeth: value.alphabeth,
            initial: value.initial,
            generates_lambda: value.generates_lambda,
        })
    }
}

impl From<Letter> for Variable {
    fn from(value: Letter) -> Self {
        Variable {
            c: value.c.to_ascii_uppercase(),
            i: 0,
        }
    }
}

impl From<Variable> for Letter {
    fn from(value: Variable) -> Self {
        Letter {
            c: value.c.to_ascii_lowercase(),
        }
    }
}

impl fmt::Debug for Variable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}_{}", self.c, self.i) // ou "{}{}" se preferir x1 em vez de x_1
    }
}

impl fmt::Debug for Letter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.c) // ou "'{}'" para diferenciar visualmente de variáveis
    }
}

impl fmt::Debug for Symbol {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Symbol::Var(v) => write!(f, "{v:?}"),
            Symbol::Letter(l) => write!(f, "{l:?}"),
        }
    }
}
