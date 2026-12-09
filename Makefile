# Commands:
# debug		builds to the /out/debug directory with the debug flag.
# release	builds to the /out/release directory with the release flag.

################################################################
# Overrideable variables (e.g. pass parameter -out=<value>):
#---------------------------------------------------------------
# Override with any value to print verbose output from each command.
v :=
verbose := $(call SwitchParam $(v),-v,)

# Path separator. Shouldn't make a difference, but you never know.
sep := /

list := abc def geh src out jabalaya

# Expected output filename without extension.
name := onedown
# Expected output file's extension.
ext := .exe
# The expected name (with extension) of the output executable.
filename := $(name)$(ext)

# Directory for 'cargo build' output of various build files,
# including the executable.
# Files generated with debug mode will be in $(out)/debug/
# Files generated with release mode will be in $(out)/release/
out := out

# Relative path to the file created by 'cargo build' in debug mode. 
debugOutput := $(out)$(sep)debug$(sep)$(filename)
# Relative path to the file created by 'cargo build' in release mode. 
releaseOutput := $(out)$(sep)release$(sep)$(filename)

# The directory where the executable file will be copied to.
bin := bin
# Relative path to the file created by 'cargo build' in unstable mode.
binOutput = $(bin)$(sep)$(filename)

# +++++++++++++++++++++++++
# Parallelism configuration
# -------------------------
# Number of parallel jobs. Minimum 1. Defaults to # of CPUs.
threads := 0

# If $(threads) is less than 1, returns empty string,
# which means commands will use workers equal to # of CPUs.
# Otherwise, returns '--jobs $(threads)',
# which limits the number of workers.
jobsParam := $(intcmp 0, $(threads), --jobs $(threads))
# ------------------------

target-dir := --target-dir $(out)
# The basic 'cargo build' command.
build := cargo build $(target-dir) $(jobsParam) $(verbose)

# Input files. If one of these has been changed since the output was,
# the command will run.
sources := src$(sep)main.rs Cargo.toml

root := 


all: debug

print: FORCE
	$(info Filename: ${filename})
	$(info Out: ${out})
	$(info Bin: ${bin})
	$(info Debug exec path: ${debugOutput})
	$(info Release exec path: ${releaseOutput})
	$(info Bin exec path: ${binOutput})
	$(info Sources: ${sources})

$(binOutput): $(sources)
	cargo install --path . --root $(bin) $(jobsParam) $(verbose)

# Builds the programme in release mode, then copies the executable to $(bin).
compile: $(binOutput)

# "Install" the programme by building in release mode, then copying it
# to a directory on the PATH.
# Installation location can be overriden by setting 'root' variable.
install: FORCE
	cargo install --path . $(call OptionalParam $(root),--root ,) $(jobsParam) $(verbose)

# Uninstall the programme again.
uninstall: FORCE
	cargo uninstall $(verbose)

clean: FORCE
	cargo clean -v $(call OptionalParam $(call FormatCleanTargets $($(out) $(bin) target)),--target-dir ,)

# Builds in release mode,
# and copies the output executable to the $(bin) directory.
# Uses unstable feature to perform the copying,
# therefore needs to use the nightly version of Cargo.
#$(binOutput): $(sources)
#	cargo +nightly build $(target-dir) --artifact-dir $(bin) \
#		-Z unstable-options $(jobsParam) -r

# Copy or move the executable file to the $(bin) directory.
debug-cp debug-mv release-cp release-mv:
	$(let command mode, \
		$(call split $@,-),\
			$($(command) \
			$($(mode)Output) \
			$(binOutput)) \
	)

# Backing command for building in release mode.
$(releaseOutput): $(sources)
	$(build) -r

# Build in release mode.
release: $(releaseOutput) release-cp

# Backing command for building in debug mode.
$(debugOutput): $(sources)
	$(build)
	debug-cp

# Build in debug mode.
debug: $(debugOutput)

.PHONY: test
test: FORCE
	$(info Sorted: $(sort $(list)))
	$(info List: $(lastword $(list)))
	$(info Count: $(words $(list)))
	$(info Output: $(call formatCleanTargets "$(out)","$(bin)"))

FORCE:

###################################
#                                 #
#            Functions            #
#                                 #
# ------------------------------- #


# Format the target-dir parameter given to 'cargo clean', and ensure that
# vital directories aren't deleted.
# Param:
# 	1: Head.
# 	2: Tail.
FormatCleanTargets = $($(1)_$(2))

#$(intcmp $(words $(1)),4,Lesser,Equal,Greater)

# Splits the input string around occurences of the given character/string,
# and returns the first and last resulting parts.
# Param:
# 	1: Input string.
# 	2: Split character.
Split = $(let parts, $(subst $(2), , $(1)),\
		$($(firstword $(parts)) $(lastword $(parts))))

# Attempts to fix the formatting of the user's input path.
# Param:
# 	1: Input string.
FormatPath = $(realpath $(strip $(1)))

# If $1 is non-empty, return '$2 $1'. Otherwise, return an empty
# string.
# Param:
# 	1: The parameter that may have been set.
# 	2: A prefix for the overriden value.
# 	3: A suffix for the overriden value.
OptionalParam = $(ifneq $(strip $($(1))),, $(strip $($2$1$3)))

# If $1 is not blank (empty or whitespace), returns $2.
# Otherwise, returns $3.
# Param:
# 	1: The switch variable to check.
# 	2: The value to return if $1 is set.
# 	3: The value to return if $1 is not set.
SwitchParam = $(ifneq $(strip $1),$2,$3)


#$(sort $(strip $(filter-out 
#				src test tests lib .,\
#				$(foreach path,\
#					$(1),\
#					$(realpath $(strip $(path)))\
#				)\
#			)\
#		)\
#	)

# Concatenate strings, each separated by the given initial character/string.
# Param:
# 	1: The delimiting character/string.
# 	2: List of strings to join.
concatInternal = $(ifneq $(strip $(2)),,$(let head tail,$(2),\
		$(ifneq $(strip $(tail)),,\
			$($(head)$(1)$(call concatInternal $(1) $(tail))\
			)\
		)\
	)\
)

Concat = $(call concatInternal $(1), $(strip $(2)))

# Returns $(2) if $(1) is not empty or whitespace.
# Param:
# 	1: The string to test.
# 	2: Value to return if string is not blank.
NotBlank = $(ifneq $($strip $(1)),,$(2))

# Returns $(2) if $(1) is empty or whitespace
# Param:
# 	1: The string to test.
# 	2: Value to return if string is blank.
IsBlank = $(ifeq $($strip $(1)),,$(2))

# Format a list so that there is a comma and a space between each of them.
# Param:
# 	1: The list.
FormatAsList = $(call Concat $(, ),$(1))
