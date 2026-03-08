clippy_config := "-W clippy::pedantic -W clippy::nursery -A clippy::missing_const_for_fn -A clippy::semicolon_if_nothing_returned -A clippy::must_use_candidate"

[private]
default:
	just -l

clippy-pedantic:
	cargo clippy -- {{clippy_config}}
clippy-pedantic-fix:
	cargo clippy --fix --lib -p loxlib -- {{clippy_config}}
clippy-pedantic-fix-dirty:
	cargo clippy --fix --lib -p loxlib --allow-dirty -- {{clippy_config}}
