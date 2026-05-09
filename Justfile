seed-admin:
	docker compose --profile tools run --rm seed-admin

seed-employee:
	docker compose --profile tools run --rm seed-employee

seed-random:
	docker compose --profile tools run --rm seed-random
