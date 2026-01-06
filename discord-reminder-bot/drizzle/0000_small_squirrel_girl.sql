CREATE TABLE "friends" (
	"discord_user_id" varchar(255) NOT NULL,
	"friend_name" varchar(255) NOT NULL,
	"last_reminded_at" timestamp DEFAULT now() NOT NULL
);
