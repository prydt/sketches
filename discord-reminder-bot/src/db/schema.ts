import { pgTable, varchar, timestamp } from "drizzle-orm/pg-core";

export const friendsTable = pgTable("friends", {
  discordUserId: varchar("discord_user_id", { length: 255 }).notNull(),
  friendName: varchar("friend_name", { length: 255 }).notNull(),
  lastRemindedAt: timestamp("last_reminded_at").notNull().defaultNow(),
});
