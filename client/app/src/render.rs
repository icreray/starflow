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
use serde::de::DeserializeOwned;
use thiserror::Error;
use walkdir::WalkDir;

use starflow_render::{
    Renderer,
    asset::{
        self as rasset, RenderAssets, Tag,
        def::{BindGroupLayout, ComputePipeline, PipelineLayout, RenderPipeline, Shader}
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

fn load_render_assets(
    mut loader: rasset::Loader<'_, Shader>
) -> Result<(), AssetLoadError> {
    let asset_root = std::env::current_dir()
        .map_err(|_| AssetLoadError::Root)?
        .join("assets");

    let started = Instant::now();
    tracing::info!(root = %asset_root.display(), "Loading render assets");

    load_shader_dir(&mut loader, asset_root.join("shaders"))?;
    let mut loader = loader.next();
    load_ron_dir::<BindGroupLayout>(&mut loader, asset_root.join("bind_group_layouts"))?;

    let pipelines_root = asset_root.join("pipelines");
    let mut loader = loader.next();
    load_ron_dir::<PipelineLayout>(&mut loader, pipelines_root.join("layouts"))?;
    let mut loader = loader.next();
    load_ron_dir::<RenderPipeline>(&mut loader, pipelines_root.join("render"))?;
    let mut loader = loader.next();
    load_ron_dir::<ComputePipeline>(&mut loader, pipelines_root.join("compute"))?;

    tracing::info!(
        elapsed = ?started.elapsed(),
        "Finished loading render assets"
    );

    Ok(())
}


fn load_shader_dir(
    loader: &mut rasset::Loader<'_, Shader>,
    directory: impl AsRef<Path>
) -> Result<(), AssetLoadError> {
    let directory = directory.as_ref();
    let files = collect_files(directory, "wgsl")?;

    tracing::info!(
        kind = %rasset::Kind::Shader,
        count = %files.len(),
        "Loading asset category"
    );

    for entry in files {
        let path = entry.path();
        let source = fs::read_to_string(path).map_err(|e| AssetLoadError::Read {
            path: path.to_path_buf(),
            source: e
        })?;
        let definition = Shader::from_source(source);
        let key = path_to_key(directory, path)?;
        loader.load(key, &definition)?;
        tracing::debug!(path = %path.display(), "Loaded asset");
    }

    Ok(())
}

fn load_ron_dir<D: rasset::def::Definition>(
    loader: &mut rasset::Loader<'_, D>,
    directory: impl AsRef<Path>
) -> Result<(), AssetLoadError>
where
    D: DeserializeOwned,
    RenderAssets: HasRegistry<D::Tag>
{
    let directory = directory.as_ref();
    let files = collect_files(directory, "ron")?;

    tracing::info!(
        kind = %D::Tag::KIND,
        count = %files.len(),
        "Loading asset category"
    );

    for entry in files {
        let path = entry.path();
        let file = File::open(path).map_err(|e| AssetLoadError::Read {
            path: path.to_path_buf(),
            source: e
        })?;
        let definition: D = ron::de::from_reader(BufReader::new(file)).map_err(|e| {
            AssetLoadError::Parse {
                path: path.to_path_buf(),
                source: e
            }
        })?;
        let key = path_to_key(directory, path)?;
        loader.load(key, &definition)?;
        tracing::debug!(
            path = %path.display(),
            "Loaded asset"
        );
    }

    Ok(())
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
