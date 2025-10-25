default:
    @just -l

seaorm-reset:
    sea-orm-cli

gen-entities:
    sea-orm-cli generate entity \
        --output-dir ./src/entity \
        --entity-format dense
