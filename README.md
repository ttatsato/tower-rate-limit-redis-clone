# tower-rate-limit-redis
A rate-limiting middleware for Tower that uses Redis as the data store.

## Development setup
- `podman` is required to spawn Redis servers in tests.

## Similar crate
- [tower-governor](https://docs.rs/crate/tower_governor/latest): uses the same algorithm but stores data in application memory.
  You might prefer this if your application runs on a single node.

## License
This project is licensed under [MPL-2.0](https://www.mozilla.org/en-US/MPL/2.0/),
except for `scripts/rate_limit.lua`, which is licensed under [MIT](https://opensource.org/license/mit).
