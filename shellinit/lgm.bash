# lgm.bash
# Source this in your shell configuration to enable the lgmcd function.
#     eval "$(lgm init bash [alias] [cd-command])"
# [alias] - The alias to use for the lgmcd function.
#           No alias set if left empty.
# [cd-command] - The command to use for changing directories.
#                Leave empty to use the default 'cd' command.
#                Provided to support shell configurations that use
#                multiple cd commands, such as zoxide.
#
# The 'lgm init bash' command outputs this file's contents to stdout.
#
# Source: https://github.com/ackledotdev/lgm/tree/master/shellinit/

LGMCD_ALIAS="%LGMCD_ALIAS%"
CD_COMMAND="%CD_COMMAND%"

if [[ -n "$LGMCD_ALIAS" ]]; then
	alias "$LGMCD_ALIAS"=lgmcd
fi

lgmcd() {
	local NICKNAME="$1"
	local REPO_PATH
	REPO_PATH=$(lgm dir "$NICKNAME" -q)
	LGM_STATUS_CODE=$?

	if [[ -z "$NICKNAME" ]]; then
			echo "lgmcd: No nickname provided." >&2
			return 1
	fi

	if [[ -z "$REPO_PATH" ]] || [[ $LGM_STATUS_CODE -eq 2 ]]; then
			echo "lgmcd: No registered repository found with nickname '$NICKNAME'." >&2
			return $LGM_STATUS_CODE
	elif [[ ! -e "$REPO_PATH" ]] || [[ $LGM_STATUS_CODE -eq 3 ]]; then
			echo "lgmcd: Repository path '$REPO_PATH' does not exist." >&2
			echo "$REPO_PATH"
			return $LGM_STATUS_CODE
	elif [[ ! -d "$REPO_PATH" ]]; then
			echo "lgmcd: Repository path '$REPO_PATH' is not a directory." >&2
			return 4
	elif [[ $LGM_STATUS_CODE -eq 5 ]]; then
			echo "lgmcd: Repository path '$REPO_PATH' does not contain a valid Git repository." >&2
			return $LGM_STATUS_CODE
	fi
	$CD_COMMAND "$REPO_PATH"
	if [[ $? -ne 0 ]]; then
			echo "lgmcd: Failed to change directory to '$REPO_PATH'." >&2
			return 6
	elif [[ -z "$_LGMCD_NOECHO" ]]; then
			echo "cd -- $REPO_PATH"
	fi
}

# lgm.bash
# Source this in your shell configuration to enable the lgmcd function.
#     eval "$(lgm init bash [alias] [cd-command])"
