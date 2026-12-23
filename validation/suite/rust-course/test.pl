#!/usr/bin/env perl
# Keep the same student command for manifest and composite suites.
use strict;
use warnings;
use FindBin qw($RealBin);
exec 'python3', "$RealBin/grade.py", @ARGV or die "python3: $!\n";
