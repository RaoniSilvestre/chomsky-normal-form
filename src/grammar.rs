use anyhow::bail;
use std::{collections::HashMap, fmt};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy, PartialOrd, Ord)]
pub struct Variable {
    c: char,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
pub struct Letter {
    c: char,
}

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash, PartialOrd, Ord)]
pub enum Symbol {
    Var(Variable),
    Letter(Letter),
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Production {
    Production(Vec<Symbol>),
    Lambda,
}

pub struct Glc {
    pub initial: Variable,
    pub variables: Vec<Variable>,
    pub alphabeth: Vec<Letter>,
    pub rules: HashMap<Variable, Vec<Production>>,
}

impl TryFrom<&str> for Variable {
    type Error = anyhow::Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let value = value.trim();

        if value.len() > 1 {
            bail!("Should be one character only");
        }

        let Some(c) = value.chars().next() else {
            bail!("Should have at least one character")
        };

        Variable::try_from(c)
    }
}

impl TryFrom<char> for Variable {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        if !value.is_uppercase() {
            bail!("Char {value} is not lowercase.")
        }

        Ok(Variable { c: value })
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

impl fmt::Display for Glc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Variáveis: [")?;
        for (i, v) in self.variables.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{v}")?;
        }
        writeln!(f, "]")?;

        write!(f, "Alfabeto:  [")?;
        for (i, a) in self.alphabeth.iter().enumerate() {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{a}")?;
        }
        writeln!(f, "]")?;
        writeln!(f, "Inicial:   {}", self.initial)?;
        writeln!(f, "Regras: {{")?;
        for (var, prods) in &self.rules {
            let rhs: Vec<String> = prods.iter().map(|p| p.to_string()).collect();
            writeln!(f, "  {var} -> {}", rhs.join(" | "))?;
        }
        write!(f, "}}")
    }
}

impl fmt::Display for Production {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Production::Lambda => write!(f, "lambda"),
            Production::Production(symbols) => {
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
        write!(f, "{}", self.c)
    }
}
