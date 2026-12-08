help:
	@echo "Targets: contract-check contract-test contract-fmt app-install app-start app-build app-test"

.PHONY: help contract-check contract-test contract-fmt app-install app-start app-build app-test

contract-check:
	cargo check

contract-test:
	cargo test

app-install:
	cd spreddit-app && npm install

app-start:
	cd spreddit-app && npm start

app-build:
	cd spreddit-app && npm run build


contract-fmt:
	cargo fmt

app-test:
	cd spreddit-app && CI=true npm test -- --watch=false
