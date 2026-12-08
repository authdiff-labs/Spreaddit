# Contract API

## `vote(uri: Bytes, amount: i32, descr: Bytes) -> State`
- `uri`: link identifier (bytes)
- `amount`: positive to upvote/submit, negative to downvote
- `descr`: description bytes (used on new submission)
- Returns updated `State`

Behavior:
- Ignores `amount == 0` or empty `uri`
- New URI + positive amount => creates article
- Existing URI => adds amount to score
- Score <= 0 => article removed

## `refr_state() -> State`
Returns full contract state.

## `get_article(uri: Bytes) -> Option<ArticleData>`
Returns one article if present.

## `article_count() -> u32`
Returns number of stored articles.


## `has_article(uri: Bytes) -> bool`
Returns `true` when an article exists for the given URI.

## `version() -> u32`
Returns the contract implementation version.

## Notes

- `vote` ignores empty URIs and zero amounts.
- A new article is only created when `amount > 0`.
- Scores are clamped by removal: when score becomes `<= 0`, the article is deleted.
