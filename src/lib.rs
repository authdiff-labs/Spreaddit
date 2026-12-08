#![no_std]
use soroban_auth::{Identifier, Signature};
use soroban_sdk::{contractimpl, contracttype, symbol, vec, Env, Symbol, Bytes, Vec, Map, log};

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ArticleData {
    pub uri: Bytes,
    pub count: i32,
    pub descr: Bytes,
    pub created: u64,
    pub updated: u64
}

#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct State {
    pub articles: Map<Bytes,ArticleData>,
}

impl State {
    fn default(env: &Env) -> Self { 
        Self { articles: Map::new(env) }
    }
}


const SUBMIT: Symbol = symbol!("SUBMIT");
const UPVOTE: Symbol = symbol!("UPVOTE");
const DOWNVOTE: Symbol = symbol!("DOWNVOTE");
const STATE: Symbol = symbol!("STATE");
const VERSION: u32 = 1;


fn get_ledger_timestamp(e: &Env) -> u64 {
    e.ledger().timestamp()
}

fn is_valid_submission(uri: &Bytes, amount: i32) -> bool {
    amount != 0 && uri.len() > 0
}


/// Spreaddit Soroban contract: stores link metadata and vote scores.
pub struct SpredditContract;

#[contractimpl]
impl SpredditContract {


    pub fn vote(env: Env, uri: Bytes, amount: i32, descr: Bytes) -> State {
        let mut state = Self::refr_state(env.clone());

        if !is_valid_submission(&uri, amount) {
            return state;
        }

        if state.articles.contains_key(uri.clone()) {
            let existing = state.articles.get_unchecked(uri.clone()).unwrap();
            let next_count = existing.count.checked_add(amount).expect("no overflow");

            if next_count <= 0 {
                state.articles.remove(uri.clone());
            } else {
                state.articles.set(
                    uri.clone(),
                    ArticleData {
                        uri: uri.clone(),
                        count: next_count,
                        descr: existing.descr,
                        created: existing.created,
                        updated: get_ledger_timestamp(&env),
                    },
                );
            }

            if amount > 0 {
                env.events().publish((UPVOTE,), (uri.clone(), amount, state.clone()));
            } else {
                env.events().publish((DOWNVOTE,), (uri.clone(), amount, state.clone()));
            }
        } else if amount > 0 {
            let tstamp = get_ledger_timestamp(&env);
            state.articles.set(
                uri.clone(),
                ArticleData {
                    uri: uri.clone(),
                    count: amount,
                    descr,
                    created: tstamp,
                    updated: tstamp,
                },
            );
            env.events().publish((SUBMIT,), (uri.clone(), amount, state.clone()));
        }

        env.storage().set(STATE, &state);
        state
    }


    pub fn get_article(env: Env, uri: Bytes) -> Option<ArticleData> {
        let state = Self::refr_state(env.clone());
        state.articles.get(uri).unwrap_or(Ok(None)).unwrap()
    }

    pub fn article_count(env: Env) -> u32 {
        Self::refr_state(env).articles.len()
    }

    pub fn has_article(env: Env, uri: Bytes) -> bool {
        Self::refr_state(env).articles.contains_key(uri)
    }

    pub fn version(_env: Env) -> u32 {
        VERSION
    }

    /// Returns the full current voting state.
    pub fn refr_state(env: Env) -> State {
        env.storage()
            .get(STATE)
            .unwrap_or_else(|| Ok(State::default(&env)))
            .unwrap()
    }
}



mod test;
