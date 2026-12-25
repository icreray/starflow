// Very basic prototype of asset loading system

use std::{
    ffi::OsStr,
    fs::{self, File},
    io::{self, BufReader},
    ops::Deref,
    path::{Path, PathBuf},
    time::Instant
};

use futures_lite::future;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;
use walkdir::WalkDir;

use starflow_render::{
    Renderer,
    asset::{
        self as rasset, RenderAssets, Shaders, def,
        stage::{self, LoaderStage}
    }
};
use starflow_utils::{collections::HasRegistry, default};
use starflow_window::Window;

use crate::ClientAppError;


pub fn initialize_renderer(window: &Window) -> Result<Renderer, ClientAppError> {
    let mut renderer =
        future::block_on(Renderer::try_new(default(), window.deref().clone()))?;
    load_render_assets(renderer.asset_loader())?;
    Ok(renderer)
}

fn load_render_assets(mut loader: rasset::Loader<'_>) -> Result<(), AssetLoadError> {
    let asset_root = std::env::current_dir()
        .map_err(|_| AssetLoadError::Root)?
        .join("assets");

    let started = Instant::now();
    tracing::info!(root = %asset_root.display(), "Loading render assets");

    load_shaders(&mut loader, &asset_root.join("shaders"))?;
    let mut loader = loader.next();
    load_ron_assets::<def::BindGroupLayout, _>(
        &mut loader,
        &asset_root.join("bind_group_layouts")
    )?;

    let pipelines_root = asset_root.join("pipelines");
    let mut loader = loader.next();
    load_ron_assets::<def::PipelineLayout, _>(
        &mut loader,
        &pipelines_root.join("layouts")
    )?;
    let mut loader = loader.next();
    load_ron_assets::<def::RenderPipeline, _>(
        &mut loader,
        &pipelines_root.join("render")
    )?;
    load_ron_assets::<def::ComputePipeline, _>(
        &mut loader,
        &pipelines_root.join("compute")
    )?;

    tracing::info!(
        elapsed = ?started.elapsed(),
        "Finished loading render assets"
    );

    Ok(())
}


#[derive(Serialize, Deserialize)]
pub struct Manifest {
    pub targets: Vec<String>
}

fn load_shaders(
    loader: &mut rasset::Loader<'_, stage::Shader>,
    directory: &Path
) -> Result<(), AssetLoadError> {
    load_asset_dir::<stage::Shader, Shaders>(
        loader,
        directory,
        "wesl",
        |loader, path| {
            let source = fs::read_to_string(path).map_err(|e| AssetLoadError::Read {
                path: path.to_path_buf(),
                source: e
            })?;
            let key = path_to_key(directory, path)?;
            loader.add_shader_module(&key, &source);
            Ok(())
        }
    )?;
    let manifest_path = directory.join("manifest.ron");
    if manifest_path.exists() {
        let manifest: Manifest = load_ron_asset(&manifest_path)?;
        for target in manifest.targets {
            tracing::info!(target = %target, "Loading target");
            loader.load_shader(target)?;
        }
    }
    Ok(())
}

fn load_ron_assets<'a, D: def::Definition, S: LoaderStage<'a>>(
    loader: &mut rasset::Loader<'a, S>,
    directory: &Path
) -> Result<(), AssetLoadError>
where
    RenderAssets: HasRegistry<D::Tag>,
    S: stage::CanLoad<D::Tag>,
    D: DeserializeOwned
{
    load_asset_dir(loader, directory, "ron", |loader, path| {
        let definition: D = load_ron_asset(path)?;
        let key = path_to_key(directory, path)?;
        loader.load(key, &definition)?;
        tracing::debug!(path = %path.display(), "Loaded asset");
        Ok(())
    })
}

fn load_asset_dir<'a, S: LoaderStage<'a>, T: rasset::Tag>(
    loader: &mut rasset::Loader<'a, S>,
    directory: impl AsRef<Path>,
    extension: &str,
    f: impl Fn(&mut rasset::Loader<'a, S>, &Path) -> Result<(), AssetLoadError>
) -> Result<(), AssetLoadError>
where
    RenderAssets: HasRegistry<T>
{
    let directory = directory.as_ref();
    let files = collect_files(directory, extension)?;

    tracing::info!(
        kind = %T::NAME,
        count = %files.len(),
        "Loading asset category"
    );

    for entry in files {
        let path = entry.path();
        f(loader, path)?;
    }

    Ok(())
}

fn load_ron_asset<T: DeserializeOwned>(path: &Path) -> Result<T, AssetLoadError> {
    let file = File::open(path).map_err(|e| AssetLoadError::Read {
        path: path.to_path_buf(),
        source: e
    })?;
    ron::de::from_reader(BufReader::new(file)).map_err(|e| AssetLoadError::Parse {
        path: path.to_path_buf(),
        source: e
    })
}


fn collect_files(
    directory: &Path,
    extension: &str
) -> Result<Vec<walkdir::DirEntry>, AssetLoadError> {
    let mut contents = Vec::new();

    if !directory.exists() {
        return Ok(contents);
    }

    for entry in WalkDir::new(directory) {
        let entry = entry.map_err(|e| AssetLoadError::TraverseDir {
            dir: directory.into(),
            source: e
        })?;

        let path = entry.path();
        if entry.file_type().is_file()
            && path.extension().and_then(OsStr::to_str) == Some(extension)
        {
            contents.push(entry);
        }
    }

    Ok(contents)
}

fn path_to_key(root: &Path, path: &Path) -> Result<rasset::Key, AssetLoadError> {
    let invalid = || AssetLoadError::InvalidPath(path.into());
    let relative = path.strip_prefix(root).map_err(|_| invalid())?;
    let relative_str = relative.to_str().ok_or_else(invalid)?;
    let file_name = relative
        .file_name()
        .and_then(OsStr::to_str)
        .ok_or_else(invalid)?;
    let stem = relative
        .file_stem()
        .and_then(OsStr::to_str)
        .ok_or_else(invalid)?;

    let mut key =
        String::with_capacity(relative_str.len() - file_name.len() + stem.len());

    for component in relative.parent().into_iter().flat_map(|p| p.components()) {
        if !key.is_empty() {
            key.push('/');
        }
        key.push_str(component.as_os_str().to_str().ok_or_else(invalid)?);
    }

    if !key.is_empty() {
        key.push('/');
    }
    key.push_str(stem);

    Ok(key.into_boxed_str())
}


// TODO: Consider to collect all errors instead of stopping on the first one
#[derive(Error, Debug)]
pub enum AssetLoadError {
    #[error("Failed to access asset root directory")]
    Root,

    #[error("Failed to traverse asset directory {dir}")]
    TraverseDir {
        dir: PathBuf,
        #[source]
        source: walkdir::Error
    },

    #[error("Invalid or non-UTF-8 asset path: `{0}`")]
    InvalidPath(PathBuf),

    #[error("Failed to read asset `{path}`: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error
    },

    #[error("Failed to parse asset `{path}`: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: ron::de::SpannedError
    },

    #[error(transparent)]
    Render(#[from] rasset::Error)
}
