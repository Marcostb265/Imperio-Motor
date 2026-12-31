# Monta o pacote completo do Motor Imperio. Uso: perl montar.pl <pacote oficial/instalação> <repositório> <compilação> <destino> <n>
use strict;use JSON::PP;use Digest::SHA;use File::Copy;use File::Path "make_path";use File::Basename;
my($old,$src,$bld,$out,$n)=@ARGV;die "destino existe" if -e $out;
sub sha{my $d=Digest::SHA->new(256);$d->addfile($_[0],"b");$d->hexdigest}
my $m=do{local $/;open my $f,"<:raw","$old/release-manifest.json" or die;decode_json(<$f>)};
my $w="x86_64-pc-windows-msvc";
my %own=("larp-launcher.exe"=>"$bld/pronto/larp-launcher.exe","tools/larp-baker.exe"=>"$bld/ferramentas/$w/release/larp-baker.exe","tools/larp-convert.exe"=>"$bld/ferramentas/$w/release/larp-convert.exe","tools/scarlett-gut.exe"=>"$bld/ferramentas/$w/release/scarlett-gut.exe","tools/larp-shader-baker.exe"=>"$bld/$w/dist/larp-shader-baker.exe","tools/larp_hal.dll"=>"$bld/hal/r/$w/release/larp_hal.dll","tools/larp_runtime.dll"=>"$bld/$w/dist/larp_runtime.dll","tools/larp_runtime_znver5.dll"=>"$bld/znver5/$w/release-znver5/larp_runtime.dll","LICENSE"=>"$src/LICENSE","README.txt"=>"$src/launcher/distribution/README.txt");
my %extra=("CREDITS.md"=>"$src/CREDITS.md","NOTICE.md"=>"$src/NOTICE.md","ALTERACOES-IMPERIO.md"=>"$src/ALTERACOES-IMPERIO.md");
my %files;my $third=0;
for my $p(sort(keys %{$m->{files}},keys %extra)){
 next if $ENV{SEM_ZEN5}&&$p eq "tools/larp_runtime_znver5.dll"; # só para ensaios
 my $from=$own{$p}//$extra{$p}//"$old/$p";
 if(!$own{$p}&&!$extra{$p}){die "alterado: $p" if sha($from) ne $m->{files}{$p}{sha256};$third++}
 make_path(dirname("$out/$p"));copy($from,"$out/$p") or die "$p: $!";
 $files{$p}={sha256=>sha("$out/$p"),size=>0+(-s "$out/$p")};
}
$m->{files}=\%files;$m->{imperio}="$n";$_->{commit}=$ENV{COMMIT}//"local" for values %{$m->{components}};
open my $f,">:raw","$out/release-manifest.json";print $f JSON::PP->new->canonical->pretty->encode($m);close $f;
print scalar(keys %files)," ficheiros, dos quais $third de terceiros sem alterações\n";
