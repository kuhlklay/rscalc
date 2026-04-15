use std::collections::HashMap;
use crate::parser::Expr;
use crate::units::{Quantity, Unit, unit_definitions};
use rust_decimal::prelude::*;

type FnPtr = fn(&[Decimal]) -> Result<Decimal, String>;

pub fn eval(expr: &Expr, vars: &mut HashMap<String, Quantity>, funcs: &HashMap<String, FnPtr>) -> Result<Quantity, String> {
    match expr {
        Expr::Number(n) => Ok(Quantity::new(Decimal::from_f64(*n).unwrap(), Unit::dimensionless())),
        Expr::Quantity(q) => Ok(q.clone()),
        Expr::Var(name) => vars.get(name).cloned().ok_or(format!("Unknown variable '{}'", name)),
        Expr::Assign { name, expr } => {
            let q = eval(expr, vars, funcs)?;
            vars.insert(name.clone(), q.clone());
            Ok(q)
        }
        Expr::Unary { op, rhs } => {
            let q = eval(rhs, vars, funcs)?;
            match op {
                '+' => Ok(q),
                '-' => Ok(Quantity::new(-q.value, q.unit)),
                '!' => Ok(Quantity::new(if q.value == Decimal::ZERO { Decimal::ONE } else { Decimal::ZERO }, Unit::dimensionless())),
                _ => Err(format!("Unknown unary op '{}'", op)),
            }
        }
        Expr::Binary { op, lhs, rhs } => {
            let a = eval(lhs, vars, funcs)?;
            let b = eval(rhs, vars, funcs)?;
            if !a.unit.is_compatible(&b.unit) {
                return Err("Incompatible units".into());
            }

            // Beide nach Standard-Einheit
            let a_std = (a.unit.to_std)(a.value);
            let b_std = (b.unit.to_std)(b.value);

            // Rechnen in Standard-Einheit
            let val_std = match op.as_str() {
                "+" => a_std + b_std,
                "-" => a_std - b_std,
                "*" => a_std * b_std,
                "/" => a_std / b_std,
                "^" => {
                    let base = a_std.to_f64().unwrap();
                    let exp = b_std.to_f64().unwrap();
                    Decimal::from_f64(base.powf(exp)).unwrap()
                }
                "<"  => if a_std <  b_std { Decimal::ONE } else { Decimal::ZERO },
                "<=" => if a_std <= b_std { Decimal::ONE } else { Decimal::ZERO },
                ">"  => if a_std >  b_std { Decimal::ONE } else { Decimal::ZERO },
                ">=" => if a_std >= b_std { Decimal::ONE } else { Decimal::ZERO },
                "==" => if (a_std - b_std).abs() < Decimal::from_f64(1e-12).unwrap() { Decimal::ONE } else { Decimal::ZERO },
                "!=" => if (a_std - b_std).abs() >= Decimal::from_f64(1e-12).unwrap() { Decimal::ONE } else { Decimal::ZERO },
                _ => return Err(format!("Unknown binary op '{}'", op)),
            };

            // Ergebnis zurück in die Einheit von `a`
            let val = (a.unit.from_std)(val_std);
            Ok(Quantity::new(val, a.unit.clone()))
        }
        Expr::Convert { expr, target_unit_str } => {
            let q = eval(expr, vars, funcs)?;
            let units = unit_definitions();
            let target_unit = units.get(target_unit_str)
                .ok_or(format!("Unknown unit '{}'", target_unit_str))?;

            if !q.unit.is_compatible(target_unit) {
                return Err(format!("Cannot convert {:?} to {}", q.unit, target_unit_str));
            }

            let value_std = (q.unit.to_std)(q.value);
            let converted = (target_unit.from_std)(value_std);
            Ok(Quantity::new(converted, target_unit.clone()))
        }
        Expr::Call { name, args } => {
            let mut evaluated: Vec<Quantity> = Vec::new();
            for a in args {
                evaluated.push(eval(a, vars, funcs)?);
            }

            // Werte ins Standard-System holen
            let mut arg_vals = Vec::new();
            for q in &evaluated {
                arg_vals.push((q.unit.to_std)(q.value));
            }

            // Einheit bestimmen: bei mehreren args -> dimensionless
            let unit = if evaluated.len() == 1 {
                evaluated[0].unit.clone()
            } else {
                Unit::dimensionless()
            };

            if let Some(f) = funcs.get(&name.to_lowercase()) {
                let res_std = f(&arg_vals)?;
                // Ergebnis zurück in die gewählte Einheit
                let res = (unit.from_std)(res_std);
                Ok(Quantity::new(res, unit))
            } else {
                Err(format!("Unknown function '{}'", name))
            }
        }
        Expr::AttachUnit { expr, target_unit_str } => {
            let q = eval(expr, vars, funcs)?;
            let units = unit_definitions();
            let target = units.get(target_unit_str)
                .ok_or_else(|| format!("Unknown unit '{}'", target_unit_str))?;

            if q.unit.is_dimensionless() {
                // Einfach Wert + neue Einheit
                Ok(Quantity::new(q.value, target.clone()))
            } else if q.unit.is_compatible(target) {
                // Normale Umrechnung über to_std / from_std
                let value_std = (q.unit.to_std)(q.value);
                let converted = (target.from_std)(value_std);
                Ok(Quantity::new(converted, target.clone()))
            } else {
                Err(format!(
                    "Unit suffix '[{}]' not compatible with [{}]",
                    target_unit_str, q.unit.name
                ))
            }
        }
    }
}