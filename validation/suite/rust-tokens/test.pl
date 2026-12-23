#!/usr/bin/env perl
# The standalone lesson and the named suite run exactly the same cases.
use strict;
use warnings;
use Digest::SHA qw(sha256_hex);
use File::Find qw(find);
use File::Temp qw(tempdir);
use JSON::PP qw(decode_json);

sub bytes {
    my ($file) = @_;
    open my $fh, '<:raw', $file or die "$file: $!\n";
    local $/;
    return scalar <$fh> // '';
}

sub inventory {
    my $manifest = decode_json(bytes('tests/manifest.json'));
    die "Unexpected token manifest\n"
        unless $manifest->{schema} == 1 && $manifest->{mode} eq '--emit-tokens';
    my $origin = decode_json(bytes('provenance.json'));
    my $prefix = $origin->{path};
    $prefix =~ s{tests\z}{} or die "Invalid upstream root\n";
    my %upstream;
    for my $entry (@{$origin->{files}}) {
        my $path = $entry->{destination};
        $path =~ s{^\Q$prefix\E}{} or die "Unexpected upstream path $path\n";
        die "Duplicate upstream file $path\n" if exists $upstream{$path};
        $upstream{$path} = $entry;
    }
    my %claimed = ('tests/manifest.json' => 1, 'tests/README.md' => 1);
    my @paths;
    for my $case (@{$manifest->{cases}}) {
        my $path = $case->{path};
        die "Invalid token case $path\n" unless $path =~ m{^tests/(?:[\w.-]+/)*[\w.-]+\.rs\z}
            && $path !~ m{/\.\.?/} && !exists $claimed{$path};
        for my $file ($path, "$path.ref", "$path.ref.stderr", "$path.ref.exit_status") {
            die "Missing fixture $file\n" unless -f $file && !-l $file;
            $claimed{$file} = 1;
        }
        my $exit = $case->{exit_status};
        die "$path: invalid or inconsistent exit status\n"
            unless $exit =~ /^[01]\z/ && bytes("$path.ref.exit_status") eq "$exit\n";
        if (exists $case->{upstream}) {
            my $entry = delete $upstream{$path} or die "Missing provenance for $path\n";
            my $repo = $origin->{repositories}{$entry->{repository}};
            my $url = "https://raw.githubusercontent.com/$repo->{github}/$repo->{commit}/$entry->{path}";
            die "Upstream mismatch for $path\n"
                unless $url eq $case->{upstream} && sha256_hex(bytes($path)) eq $entry->{sha256};
        }
        push @paths, $path;
    }
    die "Unclaimed upstream files\n" if keys %upstream;
    find({no_chdir => 1, wanted => sub {
        die "Unregistered fixture $_\n" if -l || (!-d && !$claimed{$_});
    }}, 'tests');
    die "Empty token suite\n" unless @paths;
    return @paths;
}

sub run_case {
    my ($app, $path, $dir) = @_;
    my $pid = fork();
    die "fork: $!\n" unless defined $pid;
    if (!$pid) {
        open STDIN, '<:raw', $path or die "$path: $!\n";
        open STDOUT, '>:raw', "$dir/out" or die "$dir/out: $!\n";
        open STDERR, '>:raw', "$dir/err" or die "$dir/err: $!\n";
        alarm 10;
        exec {$app} $app, '--emit-tokens', '--edition=2024' or die "exec $app: $!\n";
    }
    waitpid($pid, 0) == $pid or die "waitpid: $!\n";
    my $status = $?;
    die "$path: compiler died on signal " . ($status & 127) . "\n" if $status & 127;
    my $exit = $status >> 8;
    die "$path: compiler failed with status $exit\n" . bytes("$dir/err") if $exit > 1;
    my @errors;
    push @errors, "exit $exit" if "$exit\n" ne bytes("$path.ref.exit_status");
    for my $stream (qw(out err)) {
        my $actual = bytes("$dir/$stream");
        my $expected = bytes("$path.ref" . ($stream eq 'out' ? '' : '.stderr'));
        next if $actual eq $expected;
        my $i = 0;
        ++$i while substr($expected, $i, 1) eq substr($actual, $i, 1);
        push @errors, "std$stream differs at byte $i";
    }
    warn "$path: " . join(', ', @errors) . "\n" if @errors;
    return !@errors;
}

my $app = shift // '';
my @cases = inventory();
if ($app eq '--check') {
    die "Usage: perl test.pl --check\n" if @ARGV;
    print "rust-tokens: ", scalar @cases, " cases registered\n";
    exit 0;
}
die "Usage: perl test.pl COMPILER [tests/path.rs]\n" unless -f $app && -x $app && @ARGV <= 1;
if (@ARGV) {
    @cases = grep { $_ eq $ARGV[0] } @cases;
    die "Unknown case $ARGV[0]\n" unless @cases;
}
my $dir = tempdir(CLEANUP => 1);
my $passed = grep { run_case($app, $_, $dir) } @cases;
print "rust-tokens: $passed/", scalar @cases, " passed\n";
exit($passed == @cases ? 0 : 1);
