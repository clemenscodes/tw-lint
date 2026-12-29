{
  callPackage,
  craneLibrary,
  crateSource,
  crates,
  gates,
  lib,
  outputNames,
  self,
  version,
}:
let
  inherit (lib)
    attrNames
    concatMap
    hasInfix
    listToAttrs
    mapAttrsToList
    nameValuePair
    optionalAttrs
    ;
  testSetting = builtins.readFile "${self}/.config/nextest.toml";
  isEndToEnd = crate: hasInfix "package(=${crate.name})" testSetting;
  checkSetting =
    crate:
    {
      inputs = [ ];
      environment = { };
      features = [ ];
      kernelModules = [ ];
      tools = [ ];
    }
    // optionalAttrs (crate ? check) (callPackage crate.check { });
  selectMachine =
    crate: check:
    let
      inherit (checkSetting crate) kernelModules;
    in
    if kernelModules == [ ] then
      check
    else
      callPackage ./virtual_machine { inherit check kernelModules; };
  composeChecks =
    prefix: composeCheck:
    listToAttrs (
      map (
        crate: nameValuePair "${prefix}${crate.name}" (selectMachine crate (composeCheck crate))
      ) crates
    );
  crateChecks = composeChecks "" (
    crate:
    callPackage ./crate {
      inherit craneLibrary gates;
      inherit (crate) name;
      inherit (checkSetting crate)
        inputs
        environment
        features
        tools
        ;
      endToEnd = isEndToEnd crate;
      source = crateSource crate;
    }
  );
  coverageChecks = composeChecks "coverage-" (
    crate:
    callPackage ./coverage {
      inherit craneLibrary gates;
      inherit (crate) name;
      inherit (checkSetting crate)
        inputs
        environment
        features
        tools
        ;
      endToEnd = isEndToEnd crate;
      source = crateSource (crate // { paths = crate.paths ++ [ "gates.toml" ]; });
    }
  );
  clippyChecks = listToAttrs (
    map (
      crate:
      nameValuePair "clippy-${crate.name}" (
        callPackage ./clippy {
          inherit craneLibrary;
          inherit (crate) name;
          inherit (checkSetting crate)
            inputs
            environment
            features
            tools
            ;
          source = crateSource crate;
        }
      )
    ) crates
  );
  compilationChecks = listToAttrs (
    concatMap (
      crate:
      mapAttrsToList (
        targetName: targetTriple:
        nameValuePair "compilation-${targetName}-${crate.name}" (
          callPackage ./compilation {
            inherit craneLibrary targetTriple;
            inherit (crate) name;
            inherit (checkSetting crate) environment tools;
            source = crateSource crate;
          }
        )
      ) (crate.compilationTargets or { })
    ) crates
  );
  workspaceChecks = {
    licenses = callPackage ./licenses {
      inherit craneLibrary version;
      source = self;
    };
  };
  sourceChecks =
    crateChecks // coverageChecks // clippyChecks // compilationChecks // workspaceChecks;
in
sourceChecks
// {
  gates = callPackage ./gates {
    inherit craneLibrary gates self;
    outputNames = outputNames ++ map (name: "${name} check") (attrNames sourceChecks ++ [ "gates" ]);
  };
}
