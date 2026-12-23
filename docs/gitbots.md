# Git bots

This note describes later work. Spec 003 does not build it. Spec 003 only sends the product's mail as W3RD Smith at `smith@W3RD.io`.

## W3RD Smith

W3RD Smith is the name on the product's correspondence and the CEO of every team. The play on the name is wordsmith. Later, W3RD Smith works with a team's owner and the other members to write that team's constitution, the constitution of each tenant repository, the MVP `001` spec of each repository, and the feature specs that follow. A person stays in the loop. The agent proposes. The owner accepts.

W3RD Smith is not a user account in the current admin, and the product does not read mail sent to `smith@W3RD.io`.

## SwampAgent

SwampAgent is the GitHub bot that will carry a spec's task list through to completion in a repository: issues, pull requests, and the checks those pull requests need. W3RD Smith decides the spec with the team. SwampAgent does the task list.

Most AHA stack repositories will live in the `github.com/tokensites` organization. A tenant's stored repository slug, such as `tokensites/website`, is the pointer. The current product only stores that slug. It does not open issues or pull requests.

## Where the agents run

Both agents will be implemented in this Laravel Rust application. The jobs will call the Grok API. GitHub is the place the work lands. This application is the place the jobs are queued and reviewed.

Nothing in that chain is part of the admin, the farm sites, or the launch form.
