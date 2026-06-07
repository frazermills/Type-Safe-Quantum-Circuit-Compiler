use proc_macro::TokenStream;
use quote::quote;
use std::collections::HashSet;
use syn::fold::{self, Fold};
use syn::{parse_macro_input, parse_quote, Block, Expr, ItemFn, Pat, Stmt};

struct QuantumPass {
    deferred_bits: HashSet<String>,
}

impl Fold for QuantumPass {
    // splits blocks at `alloc!` and `measure!` assignments and nests the rest
    fn fold_block(&mut self, block: Block) -> Block {
        let mut new_stmts = Vec::new();
        let mut iter = block.stmts.into_iter();

        while let Some(stmt) = iter.next() {
            if let Stmt::Local(local) = &stmt {
                if let Pat::Ident(pat_ident) = &local.pat {
                    if let Some(local_init) = &local.init {
                        if let Expr::Macro(mac) = &*local_init.expr {
                            let path = &mac.mac.path;
                            let var_name = &pat_ident.ident;

                            if path.is_ident("alloc") {
                                let init_val = &mac.mac.tokens;
                                let rest: Vec<Stmt> = iter.collect();
                                let rest_block = self.fold_block(Block {
                                    brace_token: Default::default(),
                                    stmts: rest,
                                });
                                let new_expr: Expr = parse_quote! {
                                    mk_qbit(#init_val).bind(move |#var_name| { #rest_block })
                                };
                                new_stmts.push(Stmt::Expr(new_expr, None));

                                return Block {
                                    brace_token: Default::default(),
                                    stmts: new_stmts,
                                };
                            } else if path.is_ident("measure") {
                                let q_val = &mac.mac.tokens;
                                self.deferred_bits.insert(var_name.to_string());
                                let measured_ident =
                                    syn::Ident::new(&format!("_mq_{}", var_name), var_name.span());
                                let rest: Vec<Stmt> = iter.collect();
                                let rest_block = self.fold_block(Block {
                                    brace_token: Default::default(),
                                    stmts: rest,
                                });
                                let new_expr: Expr = parse_quote! {
                                    meas_qbit(#q_val).bind(move |(#var_name, #measured_ident)| { #rest_block })
                                };
                                new_stmts.push(Stmt::Expr(new_expr, None));

                                return Block {
                                    brace_token: Default::default(),
                                    stmts: new_stmts,
                                };
                            }
                        }
                    }
                }
            }

            let mut is_apply = false;
            let mut apply_tokens = None;

            if let Stmt::Expr(Expr::Macro(mac), _) = &stmt {
                if mac.mac.path.is_ident("apply") {
                    is_apply = true;
                    apply_tokens = Some(mac.mac.tokens.clone());
                }
            } else if let Stmt::Macro(stmt_mac) = &stmt {
                if stmt_mac.mac.path.is_ident("apply") {
                    is_apply = true;
                    apply_tokens = Some(stmt_mac.mac.tokens.clone());
                }
            }

            if is_apply {
                let apply_tokens = apply_tokens.unwrap();
                let rest: Vec<Stmt> = iter.collect();
                let rest_block = self.fold_block(Block {
                    brace_token: Default::default(),
                    stmts: rest,
                });
                let new_expr: Expr = parse_quote! {
                    apply!(#apply_tokens).then({ #rest_block })
                };
                new_stmts.push(Stmt::Expr(new_expr, None));

                return Block {
                    brace_token: Default::default(),
                    stmts: new_stmts,
                };
            }

            new_stmts.push(self.fold_stmt(stmt));
        }

        Block {
            brace_token: Default::default(),
            stmts: new_stmts,
        }
    }

    fn fold_expr(&mut self, expr: Expr) -> Expr {
        match expr {
            Expr::Macro(mac) if mac.mac.path.is_ident("apply") => {
                let tokens = &mac.mac.tokens;
                if let Ok(block) = syn::parse2::<Block>(quote! { { #tokens } }) {
                    let mut chain = quote! { Unitary::identity() };
                    for stmt in block.stmts {
                        if let Stmt::Expr(Expr::Call(call), _) = stmt {
                            if let Expr::Path(path) = &*call.func {
                                if let Some(ident) = path.path.get_ident() {
                                    let args = &call.args;
                                    chain = quote! { #chain.then(Unitary::#ident(#args)) };
                                }
                            }
                        }
                    }
                    return parse_quote! { apply_u(#chain) };
                }
                fold::fold_expr(self, Expr::Macro(mac))
            }
            Expr::If(expr_if) => {
                let folded_cond = self.fold_expr(*expr_if.cond.clone());
                let folded_then = self.fold_block(expr_if.then_branch.clone());

                if let Expr::Path(path) = &folded_cond {
                    if let Some(ident) = path.path.get_ident() {
                        if self.deferred_bits.contains(&ident.to_string()) {
                            let else_block = match &expr_if.else_branch {
                                Some((_, box_expr)) => {
                                    let folded_else = self.fold_expr(*box_expr.clone());
                                    quote! { #folded_else }
                                }
                                None => quote! { apply_u(Unitary::identity()) },
                            };
                            return parse_quote! {
                                (if #ident { #folded_then } else { #else_block })
                            };
                        }
                    }
                }
                fold::fold_expr(self, Expr::If(expr_if))
            }
            _ => fold::fold_expr(self, expr),
        }
    }
}

#[proc_macro_attribute]
pub fn quantum(_attr: TokenStream, item: TokenStream) -> TokenStream {
    let input_fn = parse_macro_input!(item as ItemFn);
    let mut pass = QuantumPass {
        deferred_bits: HashSet::new(),
    };
    let output_fn = pass.fold_item_fn(input_fn);
    quote! { #output_fn }.into()
}
