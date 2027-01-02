package main

// unavailable lists the commands that cannot do what their name says, with why.
// They fail before a tablet is opened, so none of them creates a key.
var unavailable = map[string]string{
	"snapshot": "no snapshot taken: storing configuration snapshots is not built yet",
	"rollback": "nothing rolled back: there are no stored snapshots to return to",
	"export":   "nothing exported: decree export is not built yet",
	"pause":    "nothing paused: a pause would end with this command",
	"resume":   "nothing resumed: no process stays paused between commands",
}
